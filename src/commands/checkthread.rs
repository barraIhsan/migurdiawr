use crate::{Context, Error};
use poise::{CreateReply, serenity_prelude as serenity};

/// just an internal thing dw ill soon remove this
#[poise::command(slash_command)]
pub async fn checkthread(
    ctx: Context<'_>,
    #[description = "Thread"] channel: serenity::Channel,
) -> Result<(), Error> {
    let mut thread = match channel {
        serenity::Channel::GuildThread(channel) => channel,
        other => {
            ctx.defer_ephemeral().await?;
            ctx.say(format!("Channel {} is not a thread", other))
                .await?;
            return Ok(());
        }
    };

    let is_archived = thread.thread_metadata.archived();
    let archived = ctx.say(format!("Archived: {}", is_archived)).await?;
    if is_archived {
        match thread
            .edit(ctx.http(), serenity::EditThread::new().archived(false))
            .await
        {
            Err(e) => {
                archived
                    .edit(
                        ctx,
                        CreateReply::default().content(format!(
                            "Archived: {}\nInsufficient permission: {}",
                            is_archived, e
                        )),
                    )
                    .await?;
            }
            Ok(_) => {
                archived
                    .edit(
                        ctx,
                        CreateReply::default()
                            .content(format!("Archived: {}\nDone unarchiving!", is_archived)),
                    )
                    .await?;
            }
        }
    }
    Ok(())
}
