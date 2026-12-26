use crate::plugins::PluginRegistry;

pub type Context<'a> = poise::Context<'a, Data, Error>;
pub type Error = Box<dyn std::error::Error + Send + Sync>;

pub struct Data {
        pub registry: PluginRegistry,
        pub db: Db,
}
