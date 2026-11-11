use serenity::all::{
    Channel, ChannelId, ChannelType, CommandDataOptionValue, CommandInteraction, Context,
    CreateCommand, CreateCommandOption, CreateInteractionResponse,
    CreateInteractionResponseMessage, EditInteractionResponse, EditThread,
};

pub fn register() -> CreateCommand {
    CreateCommand::new("checkthread")
        .description("Check whether a certain thread is archived or not")
        .add_option(
            CreateCommandOption::new(
                serenity::all::CommandOptionType::Channel,
                "thread",
                "The thread",
            )
            .required(true),
        )
}

async fn send_message(interaction: &CommandInteraction, ctx: &Context, message: impl Into<String>) {
    if let Err(e) = interaction
        .create_response(
            &ctx.http,
            CreateInteractionResponse::Message(
                CreateInteractionResponseMessage::new().content(message),
            ),
        )
        .await
    {
        println!("Failed to respond to: {}", e)
    }
}

async fn edit_message(interaction: &CommandInteraction, ctx: &Context, message: impl Into<String>) {
    if let Err(e) = interaction
        .edit_response(&ctx.http, EditInteractionResponse::new().content(message))
        .await
    {
        println!("Failed to edit: {}", e)
    }
}

pub async fn run(ctx: &Context, interaction: &CommandInteraction) {
    let channel_id = match &interaction.data.options[0].value {
        CommandDataOptionValue::Channel(id) => *id,
        _ => return,
    };

    let channel = match ChannelId::to_channel(channel_id, &ctx.http).await.unwrap() {
        Channel::Guild(channel) => channel,
        _ => return,
    };

    let is_thread = matches!(
        channel.kind,
        ChannelType::PrivateThread | ChannelType::PublicThread
    );

    if is_thread {
        let is_archived = channel.thread_metadata.unwrap().archived;
        send_message(interaction, ctx, format!("Archived: {}", is_archived)).await;
        if is_archived {
            match channel_id
                .edit_thread(&ctx.http, EditThread::new().archived(false))
                .await
            {
                Err(e) => {
                    edit_message(
                        interaction,
                        ctx,
                        format!("Archived: {}\nInsufficient permission: {}", is_archived, e),
                    )
                    .await;
                }
                Ok(_) => {
                    edit_message(
                        interaction,
                        ctx,
                        format!("Archived: {}\nDone unarchiving!", is_archived),
                    )
                    .await;
                }
            }
        }
    } else {
        send_message(interaction, ctx, format!("{} is not a thread", channel)).await;
    };
}
