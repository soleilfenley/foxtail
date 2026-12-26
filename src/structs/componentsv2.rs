use crate::types::Error;
use crate::hooks::use_discord::serenity;
use serde_json::Value;
use std::sync::Arc;

use crate::structs::db::Db;

pub struct MessageSender {
    http: Arc<serenity::Http>,
    pub db: Arc<Db>,
}

impl MessageSender {
    pub fn new(http: Arc<serenity::Http>, db: Arc<Db>) -> Self {
        Self { http, db }
    }

    pub async fn send_components_v2(
        &self,
        channel_id: u64,
        components: Vec<Value>,
    ) -> Result<Option<String>, Error> {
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

        let message_id = response
            .text()
            .await
            .ok()
            .and_then(|body| serde_json::from_str::<Value>(&body).ok())
            .and_then(|v| v.get("id").and_then(Value::as_str).map(str::to_string));

        Ok(message_id)
    }
}