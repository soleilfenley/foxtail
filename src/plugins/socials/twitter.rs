use crate::types::Error;
use poise::serenity_prelude as serenity;
use serde_json::{Value, json};

const MAX_GALLERY_IMAGES: usize = 10;

pub async fn send_latest(http: &serenity::Http) -> Result<(), Error> {
    let handle = std::env::var("X_USERNAME")?;
    let channel_id = std::env::var("X_CHANNEL_ID")?.parse::<u64>()?;

    let feed_client = reqwest::Client::builder()
        .user_agent("curl/8.22.0")
        .http1_only()
        .build()?;

    let feed_url = format!("https://fxtwitter.com/{handle}/feed.xml");
    let feed_response = feed_client
        .get(&feed_url)
        .header(reqwest::header::ACCEPT, "*/*")
        .send()
        .await?
        .error_for_status()?;

    let feed_body = feed_response.bytes().await?;
    let feed = feed_rs::parser::parse(feed_body.as_ref())?;

    let Some(entry) = feed.entries.first() else {
        println!("Feed fetched successfully, but it contains no entries.");
        return Ok(());
    };

    let post_url = entry
        .links
        .first()
        .map(|link| link.href.as_str())
        .ok_or("Feed entry has no post link")?;

    let post_id = post_url
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .ok_or("Could not extract post ID from feed link")?;

    let api_url = format!("https://api.fxtwitter.com/2/status/{post_id}");
    let api_client = reqwest::Client::builder()
        .user_agent("Foxtail/0.1.0")
        .build()?;

    let api_response = api_client
        .get(&api_url)
        .header(reqwest::header::ACCEPT, "application/json")
        .send()
        .await?
        .error_for_status()?;

    let api_body = api_response.text().await?;
    let api: Value = serde_json::from_str(&api_body)?;

    let status = api
        .get("status")
        .ok_or("FxEmbed response did not contain a status")?;

    let mut components = Vec::new();
    
    components.push(json!({
        "type": 10,
        "content": format!(
            "**Soleil posted a new tweet!** <:Wow:1580524033387012266><a:Tailwag:1580524163511091252>\n{post_url}"
        ),
    }));
    
    components.push(post_container(status));
    
    if let Some(quote) = status
        .get("quote")
        .filter(|quote| quote["type"] == "status")
    {
        components.push(quote_container(quote));
    }

    let payload = json!({
            "flags": 32768,
            "components": components,
    });

    let body = serde_json::to_vec(&payload)?;

    let route = serenity::http::Route::ChannelMessages { 
            channel_id: serenity::ChannelId::new(channel_id),
    };

    let request = serenity::http::Request::new(route, serenity::http::LightMethod::Post)
        .body(Some(body));

    http.request(request).await?;

    println!("Posted X status {post_id} to Discord.");

    Ok(())
}

fn post_container(status: &Value) -> Value {
    let text = status
        .get("text")
        .and_then(Value::as_str)
        .unwrap_or("(no text)");

    let author_name = status
        .get("author")
        .and_then(|author| author.get("name"))
        .and_then(Value::as_str)
        .unwrap_or("X post");

    let screen_name = status
        .get("author")
        .and_then(|author| author.get("screen_name"))
        .and_then(Value::as_str)
        .unwrap_or("");

    let author_line = if screen_name.is_empty() {
        format!("**{author_name}**")
    } else {
        format!("**{author_name} (@{screen_name})**")
    };

    let mut children = vec![
        json!({
            "type": 10,
            "content": author_line,
        }),
        json!({
            "type": 10,
            "content": format!("## {text}"),
        }),
    ];

    let photos: Vec<Value> = status
        .get("media")
        .and_then(|media| media.get("all"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|media| media.get("type").and_then(Value::as_str) == Some("photo"))
        .filter_map(|media| {
            media
                .get("url")
                .and_then(Value::as_str)
                .map(|url| json!({ "media": { "url": url } }))
        })
        .take(MAX_GALLERY_IMAGES)
        .collect();

    if !photos.is_empty() {
        children.push(json!({
            "type": 12,
            "items": photos,
        }));
    }

    json!({
        "type": 17,
        "accent_color": 1940464,
        "components": children,
    })
}

fn quote_container(status: &Value) -> Value {
    let text = status
        .get("text")
        .and_then(Value::as_str)
        .unwrap_or("(no text)");

    let author_name = status
        .get("author")
        .and_then(|author| author.get("name"))
        .and_then(Value::as_str)
        .unwrap_or("X post");

    let screen_name = status
        .get("author")
        .and_then(|author| author.get("screen_name"))
        .and_then(Value::as_str)
        .unwrap_or("");

    let quoted_line = if screen_name.is_empty() {
        format!("-# Quoted from {author_name}")
    } else {
        format!("-# Quoted from {author_name} (@{screen_name})")
    };

    let mut children = vec![
        json!({
            "type": 10,
            "content": quoted_line,
        }),
        json!({
            "type": 10,
            "content": text,
        }),
    ];

    let photos: Vec<Value> = status
        .get("media")
        .and_then(|media| media.get("all"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|media| media.get("type").and_then(Value::as_str) == Some("photo"))
        .filter_map(|media| {
            media
                .get("url")
                .and_then(Value::as_str)
                .map(|url| json!({ "media": { "url": url } }))
        })
        .take(MAX_GALLERY_IMAGES)
        .collect();

    if !photos.is_empty() {
        children.push(json!({
            "type": 12,
            "items": photos,
        }));
    }

    json!({
        "type": 17,
        "accent_color": 16777215,
        "components": children,
    })
}