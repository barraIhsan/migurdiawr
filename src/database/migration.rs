use std::{fs, path::Path};

use rusqlite::{Connection, Error};

pub fn migrate(conn: &mut Connection) -> Result<(), Error> {
    let current_version: u32 = conn.pragma_query_one(None, "user_version")?;

    let mut migration = fs::read_dir(Path::new("migrations"))
        .expect("Failed to read migrations directory")
        .map(|res| res.expect("Failed to read directory migrations").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "sql"))
        .collect::<Vec<_>>();

    migration.sort();

    for path in migration {
        let name = path
            .file_stem()
            .expect("Can't get filename")
            .to_string_lossy();
        let version = name
            .split("_")
            .next()
            .expect("Can't get migration version number")
            .parse::<u32>()
            .expect("Invalid migration filename");

        if version <= current_version {
            continue;
        }

        let sql = fs::read_to_string(path.clone()).expect("Failed to read migration file");
        let tx = conn.transaction()?;

        tx.execute_batch(&sql)?;
        tx.pragma_update(None, "user_version", version)?;
        tx.commit()?;
        println!("Successfully applied {}", name)
    }

    Ok(())
}
