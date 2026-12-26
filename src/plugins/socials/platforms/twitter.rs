use std::sync::Arc;

use crate::plugins::socials::rss::{fetch_rss_latest, FeedPost};
use crate::plugins::socials::api::fetch_api_json;
use crate::structs::componentsv2::MessageSender;
use crate::plugins::socials::POLL_INTERVAL;
use crate::structs::db::Db;
use crate::types::Error;

use crate::hooks::use_discord::serenity;
use serde_json::{Value, json};

const MAX_GALLERY_IMAGES: usize = 10;
const PLATFORM: &str = "twitter";

pub async fn run_poller(http: Arc<serenity::Http>) -> Result<(), Error> {
        let handle = std::env::var("X_USERNAME")?;
        let channel_id = std::env::var("X_CHANNEL_ID")?.parse::<u64>()?;

        let db = Arc::new(Db::open()?);
        let sender = MessageSender::new(http.clone(), db);

        let feed_url = format!("https://fxtwitter.com/{handle}/feed.xml");
        let channel = serenity::ChannelId::new(channel_id);

        loop {
                // Step 1: Fetch latest post from feed.
                let newest = match fetch_rss_latest(&feed_url).await {
                        Ok(Some(post)) => post,
                        Ok(None) => {
                                tokio::time::sleep(POLL_INTERVAL).await;
                                continue;
                        }
                        Err(error) => {
                                eprintln!("Feed poll failed: {error}");
                                tokio::time::sleep(POLL_INTERVAL).await;
                                continue;
                        }
                };

                let state = sender.db.get_platform_state(PLATFORM)?;
                let last_posted_at = state.last_posted_at.unwrap_or(0);

                if newest.created_at <=last_posted_at {
                        sender.db.update_platform_state(PLATFORM, &newest.id, newest.created_at)?;
                        tokio::time::sleep(POLL_INTERVAL).await;
                        continue;
                }

                let latest_message = match channel
                    .messages(&http, serenity::builder::GetMessages::new().limit(1))
                    .await
                {
                        Ok(mut messages) => messages.pop(),
                        Err(error) => {
                                eprintln!("Failed to fetch latest message: {error}");
                                tokio::time::sleep(POLL_INTERVAL).await;
                                continue;
                        }
                };
            
                let latest_post_id = latest_message.and_then(|msg| extract_post_id(&msg.content));
                
                if latest_post_id.as_deref() == Some(newest.id.as_str()) {
                        sender.db.update_platform_state(PLATFORM, &newest.id, newest.created_at)?;
                        tokio::time::sleep(POLL_INTERVAL).await;
                        continue;
                }

                match send_post(&sender, &channel_id, &newest).await {
                        Ok(()) => {
                                sender.db.update_platform_state(PLATFORM, &newest.id, newest.created_at)?;
                                println!("Posted X status {} to Discord.", newest.id);
                        }
                        Err(error) => {
                                eprintln!("Failed to post {}: {error}", newest.id);
                        }
                }

                tokio::time::sleep(POLL_INTERVAL).await;
        }
}

fn extract_post_id(content: &str) -> Option<String> {
        let start = content.find("/status/")?;
        let id_start = start + "/status/".len();
        let id_end = content[id_start..]
                .find(|c: char| !c.is_ascii_digit())
                .map(|i| id_start + i)
                .unwrap_or(content.len());
        Some(content[id_start..id_end].to_string())
}

async fn send_post(
    sender: &MessageSender,
    channel_id: &u64,
    post: &FeedPost,
) -> Result<(), Error> {
    let api_url = format!("https://api.fxtwitter.com/2/status/{}", post.id);
    let api = fetch_api_json(&api_url)
        .await?
    .ok_or("Empty response from status API.")?;

    let status = api
        .get("status")
        .ok_or("FxEmbed response did not contain a status")?;

    let post_url = status
        .get("url")
        .and_then(Value::as_str)
        .unwrap_or("https://x.com");
    let ping_role_id = std::env::var("X_PING_ROLE").ok();
    let role_mention = ping_role_id
        .as_deref()
        .map(|id| format!("<@&{id}>"))
        .unwrap_or_default();

    let mut components = Vec::new();

    components.push(json!({
        "type": 10,
        "content": format!(
            "**Soleil posted a new tweet, {role_mention}!** <:Wow:1580524033387012266><a:Tailwag:1580524163511091252>\n{post_url}"
        ),
    }));

    components.push(post_container(status));

    if let Some(quote) = status
        .get("quote")
        .filter(|quote| quote["type"] == "status")
    {
        components.push(quote_container(quote));
    }

    sender
        .send_components_v2(*channel_id, components)
        .await?;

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
            "content": format!("{text}"),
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