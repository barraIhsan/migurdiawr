use std::collections::HashMap;

use poise::{CreateReply, serenity_prelude as serenity};
use rusqlite::{Error::FromSqlConversionFailure, params_from_iter, types::Type::Text};
use serde::Deserialize;
use serde_json::{Value, from_str, from_value, json};

use crate::{Context, Error};

#[derive(Debug)]
struct User {
    discord: serenity::UserId,
    anilist: u32,
    score_type: String,
}

#[derive(Debug, Deserialize)]
struct Anime {
    #[serde(flatten)]
    search: Search,
    #[serde(rename = "coverImage")]
    cover_image: CoverImage,
    episodes: Option<u32>,
    #[serde(rename = "nextAiringEpisode")]
    airing: Option<Airing>,
    season: Option<String>,
    #[serde(rename = "weightedScore")]
    score: Option<u8>,
    status: Option<String>,
    #[serde(default)]
    media_list: Vec<MediaList>,
}

#[derive(Debug, Deserialize)]
struct MediaList {
    #[serde(rename = "userId")]
    user_id: u32,
    status: String,
    score: f64,
    progress: u32,
    repeat: u32,
    #[serde(rename = "completedAt")]
    completed: Option<Date>,
}

#[derive(Debug, Deserialize)]
struct Date {
    year: u16,
    month: u8,
    day: u8,
}

#[derive(Debug, Deserialize)]
struct Airing {
    episode: u32,
}

#[derive(Debug, Deserialize)]
struct CoverImage {
    #[serde(rename = "extraLarge")]
    url: String,
    color: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Search {
    id: u32,
    title: Title,
    format: Option<String>,
    #[serde(rename = "seasonYear")]
    year: Option<u16>,
}

#[derive(Debug, Deserialize)]
struct Title {
    romaji: String,
    english: Option<String>,
}

/// List users who watch said anime
#[poise::command(
    slash_command,
    install_context = "Guild|User",
    interaction_context = "Guild|BotDm|PrivateChannel"
)]
pub async fn whowatches(
    ctx: Context<'_>,
    #[description = "Name of the anime"]
    #[autocomplete = "autocomplete_anime"]
    anime: String,
    #[description = "Provide other user to be checked if you're not inside a guild"]
    other_user: Option<serenity::User>,
) -> Result<(), Error> {
    ctx.defer().await?;
    let discord_ids = get_guild_members(ctx, ctx.guild_id(), other_user).await?;
    match get_anime(ctx, anime.clone(), discord_ids).await {
        Ok((anime, users)) => {
            let mut eng_title = String::new();
            if let Some(title) = anime.search.title.english {
                eng_title = format!("-# ({})\n", title);
            }

            let embed_colour = if let Some(colour) = anime.cover_image.color {
                serenity::Colour::new(
                    u32::from_str_radix(colour.trim_start_matches("#"), 16).unwrap_or_default(),
                )
            } else {
                serenity::Colour::new(0x02A9FF)
            };

            let mut metadata = vec![];

            if let Some(format) = anime.search.format {
                metadata.push(("Format", format))
            }

            if let Some(status) = anime.status {
                metadata.push(("Status", status))
            }

            let mut episodes = anime.episodes.map_or("??".to_string(), |e| e.to_string());
            if let Some(airing) = anime.airing {
                episodes = format!("{}/{}", airing.episode - 1, episodes)
            }

            if episodes != "??" {
                metadata.push(("Episodes", episodes.clone()))
            }

            if let Some(year) = anime.search.year {
                let season = anime.season.map_or(String::new(), |s| format!("{s} "));
                metadata.push(("Season", format!("{}{}", season, year)));
            }

            if let Some(score) = anime.score {
                metadata.push(("Score", format!("<:star:1572128671106469999>{}%", score)));
            }

            let user_map: HashMap<u32, &User> =
                users.iter().map(|user| (user.anilist, user)).collect();

            let entries = if !anime.media_list.is_empty() {
                anime
                    .media_list
                    .iter()
                    .enumerate()
                    .map(|(i, entry)| {
                        format!(
                            "{}. <@{}> | {} {}",
                            i + 1,
                            user_map[&entry.user_id].discord,
                            match entry.status.as_str() {
                                "CURRENT" => format!("**Watching** ({})", entry.progress),
                                "DROPPED" => format!("**Dropped** ({})", entry.progress),
                                "PAUSED" => format!("**Paused** ({})", entry.progress),
                                "REPEATING" => format!(
                                    "**Rewatching {}x** ({})",
                                    entry.repeat + 1,
                                    entry.progress
                                ),
                                "PLANNING" => "**Planning**".to_string(),
                                "COMPLETED" => {
                                    let mut status = String::from("**Completed");

                                    if entry.repeat > 0 {
                                        status.push_str(
                                            &format!(" {}x", entry.repeat + 1).to_string(),
                                        );
                                    }
                                    status.push_str("**");
                                    if let Some(completed) = &entry.completed {
                                        status.push_str(
                                            &format!(
                                                " ({}-{:02}-{:02})",
                                                completed.year, completed.month, completed.day
                                            )
                                            .to_string(),
                                        );
                                    }
                                    status
                                }
                                _ => "**Unknown**".to_string(),
                            },
                            if let Some(score) =
                                format_score(entry.score, &user_map[&entry.user_id].score_type)
                            {
                                format!("| {score}")
                            } else {
                                "\u{200B}".to_string()
                            }
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            } else {
                "-".to_string()
            };

            ctx.send(
                CreateReply::new().embed(
                    serenity::CreateEmbed::new()
                        .title(anime.search.title.romaji)
                        .url(format!("https://anilist.co/anime/{}", anime.search.id))
                        .description(format!(
                            "{}-# {}\n\n{}\n\n**Users**\n{}",
                            eng_title,
                            metadata
                                .iter()
                                .filter(|(label, _)| !matches!(*label, "Status" | "Episodes"))
                                .map(|(_, value)| value.as_str())
                                .collect::<Vec<_>>()
                                .join(" \u{2022} "),
                            metadata
                                .iter()
                                .filter(|(label, _)| matches!(*label, "Status" | "Episodes"))
                                .map(|(label, value)| format!("**{label}**: {value}"))
                                .collect::<Vec<_>>()
                                .join("\n"),
                            entries
                        ))
                        .thumbnail(anime.cover_image.url, None)
                        .colour(embed_colour),
                ),
            )
            .await?;
        }
        Err(e) => {
            ctx.send(
                CreateReply::new().embed(
                    serenity::CreateEmbed::new()
                        .title("Anime not found")
                        .description(format!(
                            "The search term \"{anime}\" didn't come up any result\n-# Error: {e}",
                        ))
                        .colour(serenity::Colour::new(0xFF073D)),
                ),
            )
            .await?;
        }
    }
    Ok(())
}

fn format_score(score: f64, score_type: &str) -> Option<String> {
    if score == 0.0 {
        return None;
    }

    match score_type {
        "POINT_100" => Some(format!("{score:.0}/100")),
        "POINT_10" => Some(format!("{:.0}/10", (score / 10.0).round())),
        "POINT_10_DECIMAL" => Some(format!("{:.1}/10", score / 10.0)),

        // https://anilist.co/forum/thread/81997/comment/2888878
        "POINT_5" => {
            let closest = [10.0, 30.0, 50.0, 70.0, 90.0]
                .into_iter()
                .min_by(|a, b| (score - a).abs().total_cmp(&(score - b).abs()))?;

            Some(format!(
                "{}<:star:1572128671106469999>",
                ((closest + 10.0) / 20.0) as u8
            ))
        }

        "POINT_3" => {
            let closest = [35.0, 60.0, 85.0]
                .into_iter()
                .min_by(|a, b| (score - a).abs().total_cmp(&(score - b).abs()))?;

            match closest as u8 {
                35 => Some("<:smiley_1:1572128166234034267>".to_string()),
                60 => Some("<:smiley_2:1572128136982695966>".to_string()),
                85 => Some("<:smiley_3:1572128045823827989>".to_string()),
                _ => None,
            }
        }

        _ => None,
    }
}

async fn get_guild_members(
    ctx: Context<'_>,
    guild: Option<serenity::GuildId>,
    other_user: Option<serenity::User>,
) -> Result<Vec<serenity::UserId>, Error> {
    let Some(guild) = guild else {
        if let Some(other) = other_user {
            return Ok(vec![ctx.author().id, other.id]);
        }

        return Ok(vec![ctx.author().id]);
    };

    let members = guild
        .members(ctx.http(), None, None)
        .await?
        .iter()
        .filter(|user| !user.user.bot())
        .map(|user| user.user.clone().id)
        .collect::<Vec<_>>();
    Ok(members)
}

async fn get_anime(
    ctx: Context<'_>,
    anime: String,
    discord_ids: Vec<serenity::UserId>,
) -> Result<(Anime, Vec<User>), Error> {
    // get anime id
    let id: u32 = if let Some(id_data) = anime.strip_prefix("id_") {
        id_data.parse()?
    } else {
        let json = json!({"query":"query($search:String!){Media(search:$search,type:ANIME){id}}","variables":{"search":anime}});
        let al_res = ctx
            .data()
            .http
            .post("https://graphql.anilist.co")
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
            .body(json.to_string())
            .send()
            .await?
            .text()
            .await?;
        let result: Value = from_str(&al_res)?;
        let result = &result["data"]["Media"];
        if result.is_null() {
            return Err("Anime not found".into());
        } else {
            result["id"].as_u64().ok_or("Anime not found")? as u32
        }
    };

    let users: Vec<User> = {
        let placeholders = vec!["?"; discord_ids.len()].join(", ");
        let data = ctx.data();
        let conn = data.conn.lock().unwrap();
        let mut stmt = conn.prepare(&format!(
            "SELECT discord,id,rating FROM anilist_users WHERE discord IN ({placeholders})"
        ))?;

        stmt.query_map(
            params_from_iter(discord_ids.iter().map(|id| id.to_string())),
            |row| {
                let discord: String = row.get(0)?;
                let anilist: String = row.get(1)?;

                Ok(User {
                    discord: serenity::UserId::new(
                        discord
                            .parse()
                            .map_err(|e| FromSqlConversionFailure(0, Text, Box::new(e)))?,
                    ),
                    anilist: anilist
                        .parse()
                        .map_err(|e| FromSqlConversionFailure(1, Text, Box::new(e)))?,
                    score_type: row.get(2)?,
                })
            },
        )?
        .collect::<Result<Vec<_>, _>>()?
    };

    // get anime data + who watch given the ids
    let json = json!({"query":"query($id:Int!,$user_ids:[Int!]!){Media(id:$id,type:ANIME){id,title{romaji,english},format,coverImage{extraLarge,color},episodes,season,seasonYear,nextAiringEpisode{episode},weightedScore,status}Page(page:1,perPage:50){mediaList(mediaId:$id,userId_in:$user_ids){userId,status,score,progress,repeat,completedAt{year,month,day}}}}","variables":{"id":id,"user_ids":users.iter().map(|user| user.anilist).collect::<Vec<_>>()}});

    let al_res = ctx
        .data()
        .http
        .post("https://graphql.anilist.co")
        .header("Content-Type", "application/json")
        .header("Accept", "application/json")
        .body(json.to_string())
        .send()
        .await?
        .text()
        .await?;
    let result: Value = from_str(&al_res)?;

    let mut anime: Anime = from_value(result["data"]["Media"].clone())?;

    anime.media_list = from_value(result["data"]["Page"]["mediaList"].clone())?;

    Ok((anime, users))
}

async fn search_anime(ctx: Context<'_>, partial: &str) -> Result<Vec<Search>, Error> {
    println!("hit with searches: {}", partial);
    let json = json!({"query": "query($search: String!){Page(page: 1,perPage: 25){media(search: $search,type: ANIME){id,title{romaji},format,seasonYear}}}", "variables": {"search": partial}});
    let al_res = ctx
        .data()
        .http
        .post("https://graphql.anilist.co")
        .header("Content-Type", "application/json")
        .header("Accept", "application/json")
        .body(json.to_string())
        .send()
        .await?
        .text()
        .await?;
    let result: Value = from_str(&al_res)?;
    let result: Vec<Search> = from_value(result["data"]["Page"]["media"].clone())?;

    Ok(result)
}

async fn autocomplete_anime<'a>(
    ctx: Context<'_>,
    partial: &str,
) -> serenity::CreateAutocompleteResponse<'a> {
    let mut response = serenity::CreateAutocompleteResponse::new();

    if partial.len() < 2 {
        return response;
    }

    let result = match search_anime(ctx, partial).await {
        Ok(result) => result,
        Err(e) => {
            println!("error: {e}");
            return response;
        }
    };

    for anime in result {
        let mut title = anime.title.romaji;
        let mut title_limit = 94;
        let mut format = String::new();
        let mut year = String::new();

        if let Some(format_data) = anime.format {
            title_limit = 91 - format.len();
            format = format!(" ({})", format_data)
        }

        if let Some(year_data) = anime.year {
            title_limit = 88 - format.len();
            year = format!(" ({})", year_data)
        }

        if title.len() > title_limit {
            title = format!("{}...", title.chars().take(title_limit).collect::<String>());
        }

        response = response.add_choice(serenity::AutocompleteChoice::new(
            format!("{}{}{}", title, format, year),
            format!("id_{}", anime.id),
        ))
    }

    response
}
