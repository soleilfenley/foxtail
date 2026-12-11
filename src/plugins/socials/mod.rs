pub mod api;
pub mod rss;
pub mod platforms;

use crate::types::Error;
use std::{
    path::PathBuf,
    sync::Mutex,
    time::UNIX_EPOCH,
};

const POLL_INTERVAL: std::time::Duration = std::time::Duration::from_secs(10);

fn db_path() -> PathBuf {
    PathBuf::from(std::env::var("FOXTAIL_DB").unwrap_or_else(|_| "foxtail.db".to_string()))
}

fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub struct Db {
    conn: Mutex<rusqlite::Connection>,
}

impl Db {
    pub fn open() -> Result<Self, Error> {
        let connection = rusqlite::Connection::open(db_path())?;
        connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS platform_state (
                platform TEXT PRIMARY KEY,
                last_post_id TEXT,
                last_posted_at INTEGER,
                updated_at INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS sent_posts (
                platform TEXT NOT NULL,
                post_id TEXT NOT NULL,
                guild_id TEXT,
                channel_id TEXT,
                message_id TEXT,
                post_url TEXT,
                sent_at INTEGER NOT NULL,
                PRIMARY KEY (platform, post_id)
            );",
        )?;
        Ok(Self {
            conn: Mutex::new(connection),
        })
    }

    pub fn get_platform_state(&self, platform: &str) -> Result<PlatformState, Error> {
        let connection = self.conn.lock().unwrap();
        let mut statement = connection.prepare(
            "SELECT last_post_id, last_posted_at FROM platform_state WHERE platform = ?1",
        )?;
        let mut rows = statement.query([platform])?;
        if let Some(row) = rows.next()? {
            Ok(PlatformState {
                last_post_id: row.get(0)?
            })
        } else {
            Ok(PlatformState {
                last_post_id: None
            })
        }
    }

    pub fn update_platform_state(
        &self,
        platform: &str,
        last_post_id: &str,
        last_posted_at: i64,
    ) -> Result<(), Error> {
        let connection = self.conn.lock().unwrap();
        let now = unix_now();
        connection.execute(
            "INSERT INTO platform_state (platform, last_post_id, last_posted_at, updated_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(platform) DO UPDATE SET
                last_post_id = excluded.last_post_id,
                last_posted_at = excluded.last_posted_at,
                updated_at = excluded.updated_at",
            rusqlite::params![platform, last_post_id, last_posted_at, now],
        )?;
        Ok(())
    }

    pub fn record_sent_post(
        &self,
        platform: &str,
        post_id: &str,
        guild_id: Option<&str>,
        channel_id: Option<&str>,
        message_id: Option<&str>,
        post_url: &str,
    ) -> Result<(), Error> {
        let connection = self.conn.lock().unwrap();
        let now = unix_now();
        connection.execute(
            "INSERT OR REPLACE INTO sent_posts
                (platform, post_id, guild_id, channel_id, message_id, post_url, sent_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![
                platform,
                post_id,
                guild_id,
                channel_id,
                message_id,
                post_url,
                now
            ],
        )?;
        Ok(())
    }
}

pub struct PlatformState {
    pub last_post_id: Option<String>
}