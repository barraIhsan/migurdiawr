use std::sync::Mutex;

use poise::{
    Framework, FrameworkOptions,
    samples::register_globally,
    serenity_prelude::{ClientBuilder, GatewayIntents},
};
use reqwest::Client;
use rusqlite::Connection;

use crate::{
    commands::{
        anilist::{link::link, whowatches::whowatches},
        checkthread::checkthread,
        ping::ping,
        timestamp::timestamp,
    },
    database::migration::migrate,
};

type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;

struct Data {
    conn: Mutex<Connection>,
    http: Client,
}

mod commands;
mod database;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().expect("missing .env");
    let token = std::env::var("TOKEN").expect("missing discord TOKEN");
    let intents = GatewayIntents::non_privileged();

    let framework = Framework::builder()
        .options(FrameworkOptions {
            commands: vec![ping(), checkthread(), link(), whowatches(), timestamp()],
            ..Default::default()
        })
        .setup(|ctx, ready, framework| {
            Box::pin(async move {
                register_globally(ctx, &framework.options().commands).await?;
                let mut conn =
                    Connection::open("data/migurdiawr.db").expect("Failed to open database!");

                migrate(&mut conn).expect("Failed to run database migrations");

                println!("{} is online~", ready.user.name);
                Ok(Data {
                    conn: Mutex::new(conn),
                    http: Client::new(),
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
