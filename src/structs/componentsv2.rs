use crate::types::Error;
use poise::serenity_prelude as serenity;
use serde_json::Value;
use std::sync::Arc;

use crate::plugins::socials::Db;

/// Sends Components V2 messages to Discord and records them in the DB.
pub struct MessageSender {
    http: Arc<serenity::Http>,
    pub db: Db,
}

impl MessageSender {
    pub fn new(http: Arc<serenity::Http>, db: Db) -> Self {
        Self { http, db }
    }

    /// Send a Components V2 message to a channel and record it in the DB.
    pub async fn send_components_v2(
        &self,
        channel_id: u64,
        components: Vec<Value>,
        platform: &str,
        post_id: &str,
        post_url: &str,
    ) -> Result<(), Error> {
        let payload = serde_json::json!({
            "flags": 32768,
            "components": components,
        });

        let body = serde_json::to_vec(&payload)?;

        let route = serenity::http::Route::ChannelMessages {
            channel_id: serenity::ChannelId::new(channel_id),
        };

        let request = serenity::http::Request::new(route, serenity::http::LightMethod::Post)
            .body(Some(body));

        let response = self.http.request(request).await?;

        // Extract the message ID from the response to record it.
        let message_id = response
            .text()
            .await
            .ok()
            .and_then(|body| serde_json::from_str::<Value>(&body).ok())
            .and_then(|v| v.get("id").and_then(Value::as_str).map(str::to_string));

        self.db.record_sent_post(
            platform,
            post_id,
            None,
            Some(&channel_id.to_string()),
            message_id.as_deref(),
            post_url,
        )?;

        Ok(())
    }
}