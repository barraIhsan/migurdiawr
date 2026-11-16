use crate::{Context, Error};
use poise::{
    CreateReply,
    serenity_prelude::{Channel, ChannelType, EditThread},
};

/// just an internal thing dw ill soon remove this
#[poise::command(slash_command)]
pub async fn checkthread(
    ctx: Context<'_>,
    #[description = "Thread"] thread: Channel,
) -> Result<(), Error> {
    let mut channel = match thread {
        Channel::Guild(channel) => channel,
        _ => return Ok(()),
    };

    let is_thread = matches!(
        channel.kind,
        ChannelType::PrivateThread | ChannelType::PublicThread
    );

    if is_thread {
        let is_archived = channel.thread_metadata.unwrap().archived;
        let archived = ctx.say(format!("Archived: {}", is_archived)).await?;
        if is_archived {
            match channel
                .edit_thread(&ctx.http(), EditThread::new().archived(false))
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
    } else {
        ctx.say(format!("{} is not a thread", channel)).await?;
    };
    Ok(())
}
