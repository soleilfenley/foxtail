use crate::{types::{Context, Error}, use_command};

use_command! {
        #[poise::command(slash_command)]
        pub async fn ping(ctx: Context<'_>) -> Result<(), Error> {
            ctx.send(
                poise::CreateReply::default()
                    .content(format!("Pong! Thanks for checking, <@{}>!", ctx.author().id))
                    .ephemeral(true),
            )
            .await?;
            Ok(())
        }
}