
use deadpool_sqlite::rusqlite::{self, Connection, Result};

use crate::db::DB;

pub async fn init_db() -> Result<(), Box<dyn std::error::Error>> {
    let conn = DB.sql_pool.get().await?;

    conn.interact(|db| {
        init_tables(db)?;

        initialize_global_env(db)?;
        initialize_global_app(db)?;

        Ok::<(), rusqlite::Error>(())
    })
    .await??;

    Ok(()) 
}


// pub async fn init_db() -> Result<(), Box<dyn std::error::Error>> {
//     println!("Starting database initialization...");

//     let conn = DB.sql_pool.get().await?;

//     conn.interact(|db| {
//         println!("Database connection acquired.");

//         // Show the actual database file
//         let mut stmt = db.prepare("PRAGMA database_list")?;

//         let databases = stmt.query_map([], |row| {
//             Ok((
//                 row.get::<_, String>(1)?,
//                 row.get::<_, String>(2)?
//             ))
//         })?;

//         for database in databases {
//             let (name, path) = database?;
//             println!("Database: {} | Path: {}", name, path);
//         }

//         // Create tables
//         println!("Creating tables...");

//         init_tables(db)?;

//         println!("Tables created.");

//         // List all tables
//         let mut stmt = db.prepare(
//             "SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name"
//         )?;

//         let tables = stmt.query_map([], |row| {
//             row.get::<_, String>(0)
//         })?;

//         println!("Tables in database:");

//         for table in tables {
//             println!("- {}", table?);
//         }

//         Ok::<(), rusqlite::Error>(())
//     })
//     .await??;

//     println!("Database initialization completed.");

//     Ok(())
// }

pub fn initialize_global_app(db: &Connection) -> Result<()> {
    let query = "
        INSERT OR IGNORE INTO applications
        (id, name, parent_app_id, environment_id, action_ids, sequence_ids, children, context)
        VALUES ('0', 'GLOBAL', '0', '0', '[]', '[]', '[]', '{}')
    ";

    db.execute(query, [])?;
    Ok(())
}

pub fn initialize_global_env(db: &Connection) -> Result<()> {
    let query = "
        INSERT OR IGNORE INTO environments
        (environment_id, app_id, environment_name, keys_values)
        VALUES ('0', '0', 'GLOBAL', '{}')
    ";

    db.execute(query, [])?;
    Ok(())
}

pub fn create_applications_table(db: &Connection) -> Result<()> {
    let query = "
        CREATE TABLE IF NOT EXISTS applications (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            parent_app_id TEXT,
            environment_id TEXT,
            action_ids TEXT NOT NULL DEFAULT '[]',
            sequence_ids TEXT NOT NULL DEFAULT '[]',
            children TEXT NOT NULL DEFAULT '[]',
            context TEXT NOT NULL DEFAULT '{}'
        )
    ";

    db.execute(query, [])?;
    Ok(())
}

pub fn create_actions_table(db: &Connection) -> Result<()> {
    let query = "
        CREATE TABLE IF NOT EXISTS actions (
            action_id TEXT PRIMARY KEY,
            action_type TEXT NOT NULL
        )
    ";

    db.execute(query, [])?;
    Ok(())
}

pub fn create_http_actions_table(db: &Connection) -> Result<()> {
    let query = "
        CREATE TABLE IF NOT EXISTS http_actions (
            action_id TEXT PRIMARY KEY,
            action_name TEXT NOT NULL,
            app_id TEXT NOT NULL,
            environment_id TEXT,
            opts TEXT NOT NULL DEFAULT '{}'
        )
    ";

    db.execute(query, [])?;
    Ok(())
}

pub fn create_ws_actions_table(db: &Connection) -> Result<()> {
    let query = "
        CREATE TABLE IF NOT EXISTS ws_actions (
            action_id TEXT PRIMARY KEY,
            action_name TEXT NOT NULL,
            app_id TEXT NOT NULL,
            environment_id TEXT,
            opts TEXT NOT NULL DEFAULT '{}',
            messages TEXT NOT NULL DEFAULT '[]'
        )
    ";

    db.execute(query, [])?;
    Ok(())
}

pub fn create_assertions_table(db: &Connection) -> Result<()> {
    let query = "
        CREATE TABLE IF NOT EXISTS assertions (
            assertion_id INTEGER PRIMARY KEY AUTOINCREMENT,
            action_id TEXT NOT NULL,
            status_code INTEGER NOT NULL,
            assertion TEXT NOT NULL DEFAULT '[]'
                CHECK (
                    json_valid(assertion)
                    AND json_type(assertion) = 'array'
                )
        )
    ";

    db.execute(query, [])?;
    Ok(())
}

pub fn create_environments_table(db: &Connection) -> Result<()> {
    let query = "
        CREATE TABLE IF NOT EXISTS environments (
            environment_id TEXT PRIMARY KEY,
            app_id TEXT NOT NULL,
            environment_name TEXT NOT NULL,
            keys_values TEXT NOT NULL DEFAULT '{}'
        )
    ";

    db.execute(query, [])?;
    Ok(())
}

pub fn create_sequences_table(db: &Connection) -> Result<()> {
    let query = "
        CREATE TABLE IF NOT EXISTS sequences (
            sequence_id TEXT PRIMARY KEY,
            app_id TEXT NOT NULL,
            sequence_name TEXT NOT NULL,
            actions TEXT NOT NULL DEFAULT '[]',
            root_sequences TEXT NOT NULL DEFAULT '{}',
            sub_sequences TEXT NOT NULL DEFAULT '{}',
            next TEXT
        )
    ";

    db.execute(query, [])?;
    Ok(())
}

pub fn init_tables(db: &Connection) -> Result<()> {
    create_applications_table(db)?;
    create_actions_table(db)?;
    create_http_actions_table(db)?;
    create_ws_actions_table(db)?;
    create_assertions_table(db)?;
    create_environments_table(db)?;
    create_sequences_table(db)?;

    Ok(())
}
