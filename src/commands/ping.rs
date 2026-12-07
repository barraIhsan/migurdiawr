use poise::{CreateReply, serenity_prelude as serenity};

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
        CreateReply::default().embed(
            serenity::CreateEmbed::new()
                .title("hii im hereee :3")
                .color(serenity::Colour::new(0x9CA8CD))
                .image("https://files.barrsan.dev/ping.webp", None),
        ),
    )
    .await?;
    Ok(())
}
