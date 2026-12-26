use std::sync::Arc;

use crate::hooks::use_discord::serenity;
use crate::{
        plugins::{self, PluginRegistry}, 
        structs::{command::CommandRegistration, db::Db}, 
        types::{Data, Error}
};

pub async fn start() -> Result<(), Error> {
        dotenvy::dotenv().ok();
    
        let intents = serenity::GatewayIntents::non_privileged();
        let guild_id = std::env::var("GUILD_ID")?.parse::<u64>()?;
        let token = std::env::var("BOT_TOKEN")?;

        let commands: Vec<poise::Command<Data, Error>> = inventory::iter::<CommandRegistration>
            .into_iter()
            .map(|reg| (reg.build)())
            .collect();
        
        let framework = poise::Framework::builder()
                .options(poise::FrameworkOptions {
                        commands,
                        event_handler: |framework_context, event| {
                                Box::pin(async move {
                                        if let serenity::FullEvent::InteractionCreate { interaction } = event {
                                                framework_context.user_data.registry.interactions(
                                                        framework_context.user_data,
                                                        framework_context.serenity_context, 
                                                        interaction,
                                                ).await;
                                        }
                                        Ok(())
                                })
                        },
                        ..Default::default()
                })
                .setup(move |context, _ready, framework| {
                        Box::pin(async move {
                                let mut registry = PluginRegistry::new();
                                registry.register(Box::new(plugins::utility::UtilityPlugin::new()));
                                registry.register(Box::new(plugins::socials::SocialsPlugin::new(context.http.clone())));

                                let db = Db::open()?;
                                registry.init_all(&db);

                                let data = Data {
                                        registry,
                                        db: Arc::new(db),
                                        pinned_builders: std::sync::Mutex::new(std::collections::HashMap::new())
                                };
                                
                                poise::builtins::register_in_guild(
                                        context,
                                        &framework.options().commands,
                                        serenity::GuildId::new(guild_id),
                                )
                                .await?;
                    
                                Ok(data)
                        })
                })
                .build();
        
        let mut client = serenity::ClientBuilder::new(token, intents)
                .framework(framework)
                .await?;
    
        client.start().await?;
        Ok(())
}