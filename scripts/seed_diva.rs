use std::{collections::HashMap, fs, io::Error, path::Path};

use rusqlite::Connection;

fn fmt_level(level: Option<&&str>) -> Option<f32> {
    level?
        .strip_prefix("PV_LV_")?
        .replace("_", ".")
        .parse()
        .ok()
}

fn insert_db(conn: &Connection, key: &str, metadata: HashMap<&str, &str>) {
    // blacklist pv
    if ["pv_067", "pv_068", "pv_700", "pv_701", "pv_744"].contains(&key) {
        return;
    }
    let performers: Vec<&str> = (0..6)
        .filter_map(|i| {
            let performer_type = metadata
                .get(&format!("performer.{i}.type").as_str())
                .copied();
            let fixed = metadata
                .get(&format!("performer.{i}.fixed").as_str())
                .copied();
            let chara = metadata
                .get(&format!("performer.{i}.chara").as_str())
                .copied();
            if performer_type == Some("PSEUDO_SAME") {
                if fixed == Some("1") {
                    None
                } else {
                    if chara.is_none() {
                        metadata.get("performer.0.chara").copied()
                    } else {
                        chara
                    }
                }
            } else if matches!(performer_type, Some("PSEUDO_DEFAULT" | "PSEUDO_SWIM_S")) {
                Some("MIK")
            } else {
                chara
            }
        })
        .collect();

    let performer_json = serde_json::to_string(&performers).unwrap_or("[]".to_string());
    conn.execute(
        "INSERT OR REPLACE INTO diva_charts (id, date, bpm, song_name, song_name_en, easy, normal, hard, extreme, extra_extreme, slide, artist, arranger, illustrator, lyrics, manipulator, guitar_player, artist_en, arranger_en, illustrator_en, lyrics_en, manipulator_en, guitar_player_en, performer) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24)",
        rusqlite::params![
            key, metadata.get("date"), metadata.get("bpm"), metadata.get("song_name"), metadata.get("song_name_en"), fmt_level(metadata.get("difficulty.easy.0.level")), fmt_level(metadata.get("difficulty.normal.0.level")), fmt_level(metadata.get("difficulty.hard.0.level")), fmt_level(metadata.get("difficulty.extreme.0.level")), fmt_level(metadata.get("difficulty.extreme.1.level")), metadata.get("difficulty.attribute.slide").unwrap_or(&"0"), metadata.get("songinfo.music"),metadata.get("songinfo.arranger"),metadata.get("songinfo.illustrator"),metadata.get("songinfo.lyrics"),metadata.get("songinfo.manipulator"),metadata.get("songinfo.guitar_player"),metadata.get("songinfo_en.music"),metadata.get("songinfo_en.arranger"),metadata.get("songinfo_en.illustrator"),metadata.get("songinfo_en.lyrics"),metadata.get("songinfo_en.manipulator"), metadata.get("songinfo_en.guitar_player"), performer_json
        ],
    ).expect("Cannot insert db");
}

fn main() -> Result<(), Error> {
    let conn = Connection::open("data/migurdiawr.db").expect("Failed to open database");

    // get this file from the game's file
    let base = fs::read_to_string(Path::new("data/pv_db.txt"))?;
    let dlc = fs::read_to_string(Path::new("data/mdata_pv_db.txt"))?;

    let binding = base + dlc.as_str();
    let pv = binding
        .split("\n")
        .filter_map(|s| s.split_once("="))
        .filter_map(|(k, v)| {
            k.split_once(".")
                .map(|(prefix, property)| (prefix, property, v))
        });

    // this is soooooooo bad but it works and you only need to run it once to seed ig
    let wanted = [
        "bpm",
        "date",
        "song_name",
        "song_name_en",
        "difficulty.easy.0.level",
        "difficulty.normal.0.level",
        "difficulty.hard.0.level",
        "difficulty.extreme.0.level",
        "difficulty.extreme.1.level",
        "difficulty.attribute.slide",
        "songinfo.music",
        "songinfo.arranger",
        "songinfo.illustrator",
        "songinfo.lyrics",
        "songinfo.manipulator",
        "songinfo.guitar_player",
        "songinfo_en.music",
        "songinfo_en.arranger",
        "songinfo_en.illustrator",
        "songinfo_en.lyrics",
        "songinfo_en.manipulator",
        "songinfo_en.guitar_player",
        "performer.0.chara",
        "performer.1.chara",
        "performer.2.chara",
        "performer.3.chara",
        "performer.4.chara",
        "performer.5.chara",
        "performer.0.type",
        "performer.1.type",
        "performer.2.type",
        "performer.3.type",
        "performer.4.type",
        "performer.5.type",
        "performer.0.fixed",
        "performer.1.fixed",
        "performer.2.fixed",
        "performer.3.fixed",
        "performer.4.fixed",
        "performer.5.fixed",
    ];
    let mut current_key = "";
    let mut metadata: HashMap<&str, &str> = HashMap::new();
    for (key, property, value) in pv {
        if key != current_key {
            if !current_key.is_empty() {
                insert_db(&conn, current_key, metadata.clone());
            }
            metadata.clear();
            current_key = key;
        }

        if wanted.contains(&property) {
            metadata.insert(property, value);
        }
    }
    insert_db(&conn, current_key, metadata.clone());

    Ok(())
}
