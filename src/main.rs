use poise::{Framework, FrameworkOptions, builtins};
use serenity::all::{ClientBuilder, GatewayIntents};

use crate::commands::{checkthread::checkthread, ping::ping};

type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;

struct Data {}

mod commands;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().expect("missing .env");
    let token = std::env::var("TOKEN").expect("missing discord TOKEN");
    let intents = GatewayIntents::GUILD_MESSAGES;

    let framework = Framework::builder()
        .options(FrameworkOptions {
            commands: vec![ping(), checkthread()],
            ..Default::default()
        })
        .setup(|ctx, ready, framework| {
            Box::pin(async move {
                println!("{} is online~", ready.user.name);

                builtins::register_globally(ctx, &framework.options().commands).await?;
                Ok(Data {})
            })
        })
        .build();

    let mut client = ClientBuilder::new(token, intents)
        .framework(framework)
        .await
        .expect("Failed to create clients");

    if let Err(e) = client.start().await {
        println!("Failed to initialize client: {}", e);
    }
}
