use crate::{structs::db::Db, types::Error};

fn unix_now() -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0)
}

pub struct PlatformState {
        pub last_post_id: Option<String>,
        pub last_posted_at: Option<i64>,
}

impl Db {
        pub fn get_platform_state(&self, platform: &str) -> Result<PlatformState, Error> {
                let rows = self.query(
                       "SELECT last_post_id, last_posted_at FROM platform_state WHERE platform = ?1", 
                       &[&platform], 
                       |row| Ok(PlatformState {
                               last_post_id: row.get(0)? ,
                               last_posted_at: row.get(1)?,
                       }),
                )?;
                Ok(rows.into_iter().next().unwrap_or(PlatformState {
                        last_post_id: None,
                        last_posted_at: None,
                }))
        }

        pub fn update_platform_state(
                &self,
                platform: &str,
                last_post_id: &str,
                last_posted_at: i64,
        ) -> Result<(), Error> {
                let now = unix_now();
                self.execute(
                        "INSERT INTO platform_state (platform, last_post_id, last_posted_at, updated_at)
                        VALUES (?1, ?2, ?3, ?4)
                        ON CONFLICT(platform) DO UPDATE SET
                                last_post_id = excluded.last_post_id,
                                last_posted_at = excluded.last_posted_at,
                                updated_at = excluded.updated_at", 
                        &[&platform, &last_post_id, &last_posted_at, &now],
                )?;
                Ok(())
        }
}
