use crate::{hooks::use_fetch_client::fetch_client, types::Error};

pub struct FeedPost {
    pub id: String,
    pub created_at: i64,
}

pub async fn fetch_rss_latest(
    feed_url: &str,
) -> Result<Option<FeedPost>, Error> {
    let response = fetch_client()
        .get(feed_url)
        .header(reqwest::header::ACCEPT, "*/*")
        .send()
        .await?;

    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }

    let response = response.error_for_status()?;
    let body = response.bytes().await?;
    if body.is_empty() {
        return Ok(None);
    }

    let feed = match feed_rs::parser::parse(body.as_ref()) {
        Ok(feed) => feed,
        Err(_) => return Ok(None),
    };

    let Some(entry) = feed.entries.first() else {
        return Ok(None);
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

    let created_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);

    Ok(Some(FeedPost {
        id: post_id.to_string(),
        created_at,
    }))
}