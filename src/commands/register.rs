use crate::{Context, Error};
use poise::serenity_prelude::{GuildId, UserId};
use std::env;

#[poise::command(prefix_command)]
pub async fn register(ctx: Context<'_>) -> Result<(), Error> {
    if ctx.author().id
        == UserId::new(
            env::var("USER_ID")
                .expect("missing USER_ID")
                .parse()
                .expect("USER_ID is not an integer"),
        )
        && ctx.guild_id()
            == Some(GuildId::new(
                env::var("GUILD_ID")
                    .expect("missing GUILD_ID")
                    .parse()
                    .expect("GUILD_ID is not an integer"),
            ))
    {
        poise::builtins::register_application_commands_buttons(ctx).await?;
    }
    Ok(())
}
