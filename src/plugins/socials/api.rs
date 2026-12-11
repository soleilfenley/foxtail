use crate::{hooks::use_fetch_client::fetch_client, types::Error};
use serde_json::{Value};

pub struct TimelinePost {
        pub id: String,
        pub created_at: i64,
}

pub async fn fetch_api_json(
    api_url: &str,
) -> Result<Option<Value>, Error> {
    let response = fetch_client()
        .get(api_url)
        .header(reqwest::header::ACCEPT, "application/json")
        .send()
        .await?
        .error_for_status()?;

    let body = response.text().await?;
    if body.trim().is_empty() {
        return Ok(None);
    }

    match serde_json::from_str(&body) {
        Ok(value) => Ok(Some(value)),
        Err(_) => Ok(None),
    }
}

pub async fn fetch_timeline(api_url: &str) -> Result<Option<Vec<TimelinePost>>, Error> {
        let response = fetch_client()
                .get(api_url)
                .header(reqwest::header::ACCEPT, "*/*")
                .send()
                .await?;

        if response.status() == reqwest::StatusCode::NO_CONTENT {
                return Ok(None);
        };

        let response = response.error_for_status()?;
        let body = response.text().await?;
        if body.trim().is_empty() {
                return Ok(None);
        }

        let api: Value = match serde_json::from_str(&body) {
            Ok(value) => value,
            Err(_) => return Ok(None,)
        };

        let results = api
                .get("results")
                .and_then(Value::as_array)
                .ok_or("Timeline response had no results")?;

        let posts = results
            .iter()
            .filter_map(|post| {
                    let id = post.get("id").and_then(Value::as_str)?;
                    let created_at = post.get("created_timestamp").and_then(Value::as_i64)?;
                    Some(TimelinePost {
                            id: id.to_string(),
                            created_at,
                    })
            })
            .collect();

        Ok(Some(posts))
}
