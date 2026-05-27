// crates/storage/src/candle_repo.rs

use crate::error::StorageError;
use risk_core::candle::Candle;
use risk_core::timeframe::Timeframe;
use rust_decimal::Decimal;
use sqlx::SqlitePool;
use std::str::FromStr;

pub async fn insert_candle(pool: &SqlitePool, candle: &Candle) -> Result<(), StorageError> {
    let timeframe = candle.timeframe.to_string();
    let open = candle.open.to_string();
    let high = candle.high.to_string();
    let low = candle.low.to_string();
    let close = candle.close.to_string();
    let volume = candle.volume.to_string();

    sqlx::query(
        "INSERT OR IGNORE INTO candles
             (symbol, timeframe, open, high, low, close, volume, timestamp_ms)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&candle.symbol)
    .bind(&timeframe)
    .bind(&open)
    .bind(&high)
    .bind(&low)
    .bind(&close)
    .bind(&volume)
    .bind(candle.timestamp_ms)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn load_candles(
    pool: &SqlitePool,
    symbol: &str,
    timeframe: Timeframe,
    limit: i64,
) -> Result<Vec<Candle>, StorageError> {
    let tf = timeframe.to_string();

    let rows = sqlx::query_as::<_, CandleRow>(
        "SELECT symbol, timeframe, open, high, low, close, volume, timestamp_ms
         FROM candles
         WHERE symbol = ? AND timeframe = ?
         ORDER BY timestamp_ms DESC
         LIMIT ?",
    )
    .bind(symbol)
    .bind(&tf)
    .bind(limit)
    .fetch_all(pool)
    .await?;

    let mut candles = Vec::with_capacity(rows.len());

    for row in rows {
        let open = parse_decimal(&row.open)?;
        let high = parse_decimal(&row.high)?;
        let low = parse_decimal(&row.low)?;
        let close = parse_decimal(&row.close)?;
        let volume = parse_decimal(&row.volume)?;
        let tf = parse_timeframe(&row.timeframe);

        match Candle::new(
            &row.symbol,
            tf,
            open,
            high,
            low,
            close,
            volume,
            row.timestamp_ms,
        ) {
            Ok(c) => candles.push(c),
            Err(e) => eprintln!("Skipping invalid candle: {}", e),
        }
    }

    candles.reverse();
    Ok(candles)
}

pub async fn candle_count(
    pool: &SqlitePool,
    symbol: &str,
    timeframe: Timeframe,
) -> Result<i64, StorageError> {
    let tf = timeframe.to_string();

    let row = sqlx::query_as::<_, CountRow>(
        "SELECT COUNT(*) as count FROM candles WHERE symbol = ? AND timeframe = ?",
    )
    .bind(symbol)
    .bind(&tf)
    .fetch_one(pool)
    .await?;

    Ok(row.count)
}

/// Internal row types for sqlx deserialization
#[derive(sqlx::FromRow)]
struct CandleRow {
    symbol: String,
    timeframe: String,
    open: String,
    high: String,
    low: String,
    close: String,
    volume: String,
    timestamp_ms: i64,
}

#[derive(sqlx::FromRow)]
struct CountRow {
    count: i64,
}

fn parse_decimal(s: &str) -> Result<Decimal, StorageError> {
    Decimal::from_str(s).map_err(|e| StorageError::DecimalParse(e.to_string()))
}

fn parse_timeframe(s: &str) -> Timeframe {
    match s {
        "1s" => Timeframe::Second1,
        "1m" => Timeframe::Minute1,
        "5m" => Timeframe::Minute5,
        "15m" => Timeframe::Minute15,
        "30m" => Timeframe::Minute30,
        "1h" => Timeframe::Hour1,
        "4h" => Timeframe::Hour4,
        "1d" => Timeframe::Day1,
        "1w" => Timeframe::Week1,
        "1M" => Timeframe::Month1,
        _ => Timeframe::Minute1,
    }
}
