use serenity::{builder::CreateEmbed, model::Colour};

use crate::{Context, Error};

/// おはよう
#[poise::command(slash_command)]
pub async fn ping(ctx: Context<'_>) -> Result<(), Error> {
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
