use crate::types::{Context, Error};

/// Replies with "Pong!" and thanks the user.
#[poise::command(slash_command)]
pub async fn ping(ctx: Context<'_>) -> Result<(), Error> {
    ctx.send(
        poise::CreateReply::default()
            .content(format!(
                "Pong! Thanks for checking, <@{}>!",
                ctx.author().id
            ))
            .ephemeral(true),
    )
    .await?;

    Ok(())
}
