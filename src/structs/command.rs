use crate::types::{Data, Error};

pub struct CommandRegistration {
        pub build: fn() -> poise::Command<Data, Error>
}

impl CommandRegistration {
        pub const fn new(build: fn() -> poise::Command<Data, Error>) -> Self {
                Self { build }
        }
}

inventory::collect!(CommandRegistration);