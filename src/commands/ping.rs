use poise::serenity_prelude::{Colour, CreateEmbed};

use crate::{Context, Error};

/// おはよう
#[poise::command(
    slash_command,
    install_context = "Guild|User",
    interaction_context = "Guild|BotDm|PrivateChannel"
)]
pub async fn ping(ctx: Context<'_>) -> Result<(), Error> {
    ctx.defer().await?;
    ctx.send(
        poise::CreateReply::default().embed(
            CreateEmbed::new()
                .title("ahoy")
                .color(Colour::new(0xE64C82))
                .image("https://c.tenor.com/iGDFKT0wKs0AAAAd/tenor.gif"),
        ),
    )
    .await?;
    Ok(())
}
