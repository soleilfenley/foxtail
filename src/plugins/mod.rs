use poise::serenity_prelude as serenity;

use crate::structs::db::Db;

pub mod socials;
pub mod utility;

pub trait Plugin: Send + Sync {
        fn init(&self, db: &Db);
        fn interactions(&self, context: &serenity::Context, interaction: &serenity::Interaction);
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
        
        pub fn interactions(&self, context: &serenity::Context, interaction: &serenity::Interaction) {
                for plugin in &self.plugins {
                        plugin.interactions(context, interaction);
                }
        }
}