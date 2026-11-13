use poise::CreateReply;
use reqwest::Client;
use rusqlite::OptionalExtension;
use serde::Deserialize;
use serde_json::{Value, from_str, from_value, json};

use crate::{Context, Error};

#[derive(Deserialize)]
struct User {
    id: u32,
    name: String,
    avatar: Avatar,
    #[serde(rename = "mediaListOptions")]
    mlo: MediaListOptions,
}

#[derive(Deserialize)]
struct Avatar {
    #[serde(rename = "medium")]
    url: String,
}

#[derive(Deserialize)]
struct MediaListOptions {
    #[serde(rename = "scoreFormat")]
    format: String,
}

/// Link your anilist account
#[poise::command(slash_command)]
pub async fn link(ctx: Context<'_>, username: String) -> Result<(), Error> {
    let discord_id = ctx.author().id.get().to_string();

    let existing_user = {
        ctx.data()
            .conn
            .lock()
            .unwrap()
            .query_row(
                "SELECT name FROM users WHERE discord = ?1",
                [&discord_id],
                |row| row.get::<_, String>(0),
            )
            .optional()?
    };

    if let Some(username) = existing_user {
        ctx.say(format!("Already linked as **{username}**!"))
            .await?;
        return Ok(());
    }

    let chat = ctx.say("Getting user data...").await?;
    let client = Client::new();
    let json = json!({"query": "query($name: String){User(name: $name){id,name,avatar{medium},mediaListOptions{scoreFormat}}}", "variables": {"name": username}});
    let al_res = client
        .post("https://graphql.anilist.co")
        .header("Content-Type", "application/json")
        .header("Accept", "application/json")
        .body(json.to_string())
        .send()
        .await?
        .text()
        .await?;

    let result: Value = from_str(&al_res)?;
    let result = &result["data"]["User"];
    if result.is_null() {
        chat.edit(
            ctx,
            CreateReply::new().content(format!("AniList user {username} doesn't exist!")),
        )
        .await?;
        return Ok(());
    }

    let user: User = from_value(result.clone())?;
    {
        let conn = ctx.data().conn.lock().unwrap();
        conn.execute(
            "INSERT INTO users (discord, id, name, avatar, rating) VALUES (?1, ?2, ?3, ?4, ?5)",
            [
                ctx.author().id.get().to_string(),
                user.id.to_string(),
                user.name.clone(),
                user.avatar.url,
                user.mlo.format,
            ],
        )?;
    }

    chat.edit(
        ctx,
        CreateReply::new().content(format!("Linked as **{}**!", user.name)),
    )
    .await?;

    Ok(())
}
