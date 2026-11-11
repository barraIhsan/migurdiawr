use serenity::all::{
    CommandInteraction, Context, CreateCommand, CreateInteractionResponse,
    CreateInteractionResponseMessage,
};

pub fn register() -> CreateCommand {
    CreateCommand::new("ping").description("ahoyyy")
}

pub async fn run(ctx: &Context, interaction: &CommandInteraction) {
    let response = CreateInteractionResponseMessage::new().content("ahoy");
    let response = CreateInteractionResponse::Message(response);

    let msg = interaction.create_response(&ctx.http, response).await;
    if let Err(e) = msg {
        println!("Failed to respond to ping command: {}", e)
    }
}
