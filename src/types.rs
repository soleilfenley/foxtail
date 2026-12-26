use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use crate::plugins::PluginRegistry;
use crate::structs::{db::Db, pinnedpost::PinnedPostBuilder};

pub type Context<'a> = poise::Context<'a, Data, Error>;
pub type Error = Box<dyn std::error::Error + Send + Sync>;

pub struct Data {
        pub registry: PluginRegistry,
        pub db: Arc<Db>,
        pub pinned_builders: Mutex<HashMap<u64, PinnedPostBuilder>>,
}