use async_trait::async_trait;

use crate::hooks::use_discord::serenity;

use crate::{structs::db::Db, types::Data};

pub mod socials;
pub mod utility;

#[async_trait]
pub trait Plugin: Send + Sync {
        fn init(&self, db: &Db);
        async fn interactions(&self, data: &Data, context: &serenity::Context, interaction: &serenity::Interaction);
}

pub struct PluginRegistry {
        plugins: Vec<Box<dyn Plugin>>,
}

impl PluginRegistry {
        pub fn new() -> Self {
                Self { plugins: Vec::new() }
        }

        pub fn register(&mut self, plugin: Box<dyn Plugin>) {
                self.plugins.push(plugin);
        }

        pub fn init_all(&self, db: &Db) {
                for plugin in &self.plugins {
                        plugin.init(db);
                }
        }
        
        pub async fn interactions(&self, data: &Data, context: &serenity::Context, interaction: &serenity::Interaction) {
                for plugin in &self.plugins {
                        plugin.interactions(data, context, interaction).await;
                }
        }
}