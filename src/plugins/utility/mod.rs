use async_trait::async_trait;

use crate::hooks::use_discord::serenity;
use crate::{structs::db::Db, types::Data};

use super::Plugin;

pub mod ping;
pub mod pin;

pub struct UtilityPlugin;

impl UtilityPlugin {
        pub fn new() -> Self {
                Self
        }
}

#[async_trait]
impl Plugin for UtilityPlugin {
        fn init(&self, _db: &Db) {}
        
        async fn interactions(&self, data: &Data, context: &serenity::Context, interaction: &serenity::Interaction) {
                pin::handle_interaction(data, context, interaction).await;
        }
}