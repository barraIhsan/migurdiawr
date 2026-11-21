use poise::serenity_prelude::Message;

use crate::{Context, Error};

/// Get timestamp of a message down to the miliseconds,
/// very helpful especially on mobile where you can't see
/// the individual text's timestamp unlike on desktop
#[poise::command(
    context_menu_command = "Get timestamp",
    install_context = "Guild|User",
    interaction_context = "Guild|BotDm|PrivateChannel"
)]
pub async fn timestamp(ctx: Context<'_>, msg: Message) -> Result<(), Error> {
    let ts = msg.timestamp;
    ctx.defer_ephemeral().await?;
    ctx.say(format!(
        "<t:{}:S> and {} miliseconds",
        ts.timestamp(),
        ts.timestamp_subsec_millis()
    ))
    .await?;
    Ok(())
}
