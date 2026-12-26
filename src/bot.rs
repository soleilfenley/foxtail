use poise::serenity_prelude as serenity;
use crate::{plugins, types::Error};

pub async fn start() -> Result<(), Error> {
        dotenvy::dotenv().ok();
    
        let intents = serenity::GatewayIntents::non_privileged();
        let guild_id = std::env::var("GUILD_ID")?.parse::<u64>()?;
        let token = std::env::var("BOT_TOKEN")?;

        let framework = poise::Framework::builder()
                .options(poise::FrameworkOptions {
                        commands: vec![plugins::utility::ping()],
                        ..Default::default()
                })
                .setup(move |ctx, _ready, framework| {
                        Box::pin(async move {
                                poise::builtins::register_in_guild(
                                        ctx,
                                        &framework.options().commands,
                                        serenity::GuildId::new(guild_id),
                                )
                                .await?;

                                let http = ctx.http.clone();
                                tokio::spawn(async move {
                                        if let Err(error) = plugins::socials::platforms::twitter::run_poller(http).await {
                                                eprintln!("Twitter poller stopped: {error}");
                                        }
                                });
                    
                                Ok(())
                        })
                })
                .build();
        
        let mut client = serenity::ClientBuilder::new(token, intents)
                .framework(framework)
                .await?;
    
        client.start().await?;
        Ok(())
}