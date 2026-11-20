use std::sync::Mutex;

use poise::{
    Framework, FrameworkOptions,
    samples::register_globally,
    serenity_prelude::{ClientBuilder, GatewayIntents},
};
use reqwest::Client;
use rusqlite::Connection;

use crate::commands::{
    anilist::{link::link, whowatches::whowatches},
    checkthread::checkthread,
    ping::ping,
};

type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;

struct Data {
    conn: Mutex<Connection>,
    http: Client,
}

mod commands;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().expect("missing .env");
    let token = std::env::var("TOKEN").expect("missing discord TOKEN");
    let intents = GatewayIntents::non_privileged();

    let framework = Framework::builder()
        .options(FrameworkOptions {
            commands: vec![ping(), checkthread(), link(), whowatches()],
            ..Default::default()
        })
        .setup(|ctx, ready, framework| {
            Box::pin(async move {
                register_globally(ctx, &framework.options().commands).await?;
                let conn = Connection::open("migurdiawr.db").expect("Failed to open database!");

                conn.execute(
                    "CREATE TABLE IF NOT EXISTS users (
                        discord TEXT PRIMARY KEY,
                        id TEXT NOT NULL,
                        name TEXT NOT NULL,
                        avatar TEXT NOT NULL,
                        rating TEXT NOT NULL CHECK (rating IN ('POINT_3', 'POINT_5', 'POINT_10', 'POINT_10_DECIMAL', 'POINT_100'))
                    )",
                    [],
                )
                .expect("Failed to create users table");

                println!("{} is online~", ready.user.name);
                Ok(Data {
                    conn: Mutex::new(conn),
                    http: Client::new()
                })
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
