use serenity::{
    all::{
        ClientBuilder, Command, Context, EventHandler, GatewayIntents, GuildId, Interaction, Ready,
    },
    async_trait,
};

mod commands;

struct Handler;
#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, ctx: Context, ready: Ready) {
        println!("{} is online~", ready.user.name);

        let guild_id: u64 = dotenv::var("GUILD_ID")
            .unwrap()
            .parse()
            .expect("Guild id is not an integer");

        let guild_id = GuildId::new(guild_id);

        guild_id
            .set_commands(
                &ctx.http,
                vec![
                    commands::ping::register(),
                    commands::checkthread::register(),
                ],
            )
            .await
            .unwrap();

        Command::set_global_commands(
            &ctx.http,
            vec![
                commands::ping::register(),
                commands::checkthread::register(),
            ],
        )
        .await
        .unwrap();
    }

    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        if let Interaction::Command(cmd) = interaction {
            match cmd.data.name.as_str() {
                "ping" => {
                    commands::ping::run(&ctx, &cmd).await;
                }
                "checkthread" => {
                    commands::checkthread::run(&ctx, &cmd).await;
                }
                _ => {}
            }
        }
    }
}
#[tokio::main]
async fn main() {
    let token = dotenv::var("TOKEN").unwrap();
    let intents = GatewayIntents::GUILD_MESSAGES;
    let mut clients = ClientBuilder::new(&token, intents)
        .event_handler(Handler)
        .await
        .expect("Failed to create clients");

    if let Err(e) = clients.start().await {
        println!("Failed to initialize client: {}", e);
    }
}
