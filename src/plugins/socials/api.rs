use crate::{hooks::use_fetch_client::fetch_client, types::Error};
use serde_json::{Value};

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