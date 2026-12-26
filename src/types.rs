use std::collections::HashMap;
use std::sync::Mutex;
use crate::structs::pinnedpost::PinnedPostBuilder;

pub type Context<'a> = poise::Context<'a, Data, Error>;
pub type Error = Box<dyn std::error::Error + Send + Sync>;

pub struct Data {
        pub pinned_builders: Mutex<HashMap<u64, PinnedPostBuilder>>,
}