use std::sync::{Arc, Mutex};

use poise::{Framework, FrameworkOptions, serenity_prelude as serenity};

use crate::{
    commands::{
        anilist::{link::link, whowatches::whowatches},
        checkthread::checkthread,
        ping::ping,
        register::register,
        timestamp::timestamp,
    },
    database::migration::migrate,
};

type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;

struct Data {
    conn: Mutex<rusqlite::Connection>,
    http: reqwest::Client,
}

struct EventHandler;

#[serenity::async_trait]
impl serenity::EventHandler for EventHandler {
    async fn dispatch(&self, _ctx: &serenity::Context, event: &serenity::FullEvent) {
        if let serenity::FullEvent::Ready {
            data_about_bot: ready,
            ..
        } = event
        {
            println!("{} is online~", ready.user.name);
        }
    }
}

mod commands;
mod database;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().expect("missing .env");
    let token = serenity::Token::from_env("TOKEN").expect("missing discord TOKEN");
    let intents = serenity::GatewayIntents::non_privileged();

    let mut conn =
        rusqlite::Connection::open("data/migurdiawr.db").expect("Failed to open database!");
    migrate(&mut conn).expect("Failed to run database migrations");

    let options = FrameworkOptions {
        commands: vec![
            register(),
            ping(),
            checkthread(),
            link(),
            whowatches(),
            timestamp(),
        ],
        ..Default::default()
    };

    let mut client = serenity::ClientBuilder::new(token, intents)
        .framework(Box::new(Framework::new(options)))
        .data(Arc::new(Data {
            conn: Mutex::new(conn),
            http: reqwest::Client::new(),
        }))
        .event_handler(Arc::new(EventHandler))
        .await
        .expect("Failed to create clients");

    if let Err(e) = client.start().await {
        println!("Failed to initialize client: {}", e);
    }
}
