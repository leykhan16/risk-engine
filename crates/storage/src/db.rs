// crates/storage/src/db.rs

use crate::error::StorageError;
use sqlx::SqlitePool;
use sqlx::sqlite::SqliteConnectOptions;
use std::str::FromStr;

pub async fn init_db(database_url: &str) -> Result<SqlitePool, StorageError> {
    let options = SqliteConnectOptions::from_str(database_url)
        .map_err(StorageError::Database)?
        .create_if_missing(true);

    let pool = SqlitePool::connect_with(options)
        .await
        .map_err(StorageError::Database)?;

    // Run migrations manually — no macro needed
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS candles (
            id           INTEGER PRIMARY KEY AUTOINCREMENT,
            symbol       TEXT    NOT NULL,
            timeframe    TEXT    NOT NULL,
            open         TEXT    NOT NULL,
            high         TEXT    NOT NULL,
            low          TEXT    NOT NULL,
            close        TEXT    NOT NULL,
            volume       TEXT    NOT NULL,
            timestamp_ms INTEGER NOT NULL,
            created_at   INTEGER NOT NULL DEFAULT (unixepoch() * 1000),
            UNIQUE(symbol, timeframe, timestamp_ms)
        )",
    )
    .execute(&pool)
    .await?;

    sqlx::query(
        "CREATE INDEX IF NOT EXISTS idx_candles_symbol_timeframe
         ON candles(symbol, timeframe, timestamp_ms DESC)",
    )
    .execute(&pool)
    .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS positions (
            id             TEXT    PRIMARY KEY,
            symbol         TEXT    NOT NULL,
            asset_class    TEXT    NOT NULL,
            quote_currency TEXT    NOT NULL,
            side           TEXT    NOT NULL,
            quantity       TEXT    NOT NULL,
            entry_price    TEXT    NOT NULL,
            current_price  TEXT    NOT NULL,
            exit_price     TEXT,
            status         TEXT    NOT NULL,
            opened_at      INTEGER NOT NULL,
            closed_at      INTEGER,
            created_at     INTEGER NOT NULL DEFAULT (unixepoch() * 1000)
        )",
    )
    .execute(&pool)
    .await?;

    sqlx::query(
        "CREATE INDEX IF NOT EXISTS idx_positions_symbol
         ON positions(symbol, status)",
    )
    .execute(&pool)
    .await?;

    println!("Database initialised: {}", database_url);
    Ok(pool)
}
