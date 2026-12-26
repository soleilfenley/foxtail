use async_trait::async_trait;
use crate::{structs::db::Db, types::Data};
use crate::hooks::use_discord::serenity;
use std::sync::Arc;
use super::Plugin;

pub mod api;
pub mod db;
pub mod platforms;
pub mod rss;

pub struct SocialsPlugin;

impl SocialsPlugin {
    pub fn new(http: Arc<serenity::Http>) -> Self {
        let h = http.clone();
        tokio::spawn(async move {
            if let Err(e) = platforms::twitter::run_poller(h).await {
                eprintln!("Twitter poller stopped: {e}");
            }
        });
        Self
    }
}

#[async_trait]
impl Plugin for SocialsPlugin {
        fn init(&self, db: &Db) {
                if let Err(e) = db.execute_batch(
                        "CREATE TABLE IF NOT EXISTS platform_state (
                                platform TEXT PRIMARY KEY,
                                last_post_id TEXT,
                                last_posted_at INTEGER,
                                updated_at INTEGER NOT NULL
                        );
                        CREATE TABLE IF NOT EXISTS pinned_posts (
                                channel_id TEXT PRIMARY KEY,
                                message_id TEXT,
                                components TEXT NOT NULL,
                                created_at INTEGER NOT NULL
                        );",
                ) {
                        eprintln!("Failed to init socials tables: {e}")
                }
        }
        
        async fn interactions(&self, _data: &Data, _context: &serenity::Context, _interaction: &serenity::Interaction) {}
}

pub const POLL_INTERVAL: std::time::Duration = std::time::Duration::from_secs(10);