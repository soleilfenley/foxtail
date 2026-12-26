use poise::serenity_prelude as serenity;
use crate::structs::db::Db;

use super::Plugin;

pub mod ping;

pub struct UtilityPlugin;

impl UtilityPlugin {
        pub fn new() -> Self {
                Self
        }
}

impl Plugin for UtilityPlugin {
        fn init(&self, _db: &Db) {}
        fn interactions(&self, _context: &serenity::Context, _interaction: &serenity::Interaction) {}
}