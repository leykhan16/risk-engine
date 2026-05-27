// crates/storage/src/position_repo.rs

use crate::error::StorageError;
use portfolio::position::Position;
use portfolio::side::Side;
use risk_core::asset::{Asset, AssetClass};
use rust_decimal::Decimal;
use sqlx::SqlitePool;
use std::str::FromStr;
use uuid::Uuid;

pub async fn save_position(pool: &SqlitePool, position: &Position) -> Result<(), StorageError> {
    let id = position.id.to_string();
    let asset_class = format!("{:?}", position.asset.asset_class);
    let side = format!("{:?}", position.side);
    let quantity = position.quantity.to_string();
    let entry_price = position.entry_price.to_string();
    let current_price = position.current_price.to_string();
    let exit_price = position.exit_price.map(|p| p.to_string());
    let status = format!("{:?}", position.status);

    sqlx::query(
        "INSERT OR REPLACE INTO positions
             (id, symbol, asset_class, quote_currency, side,
              quantity, entry_price, current_price, exit_price,
              status, opened_at, closed_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&position.asset.symbol)
    .bind(&asset_class)
    .bind(&position.asset.quote_currency)
    .bind(&side)
    .bind(&quantity)
    .bind(&entry_price)
    .bind(&current_price)
    .bind(&exit_price)
    .bind(&status)
    .bind(position.opened_at)
    .bind(position.closed_at)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn load_open_positions(pool: &SqlitePool) -> Result<Vec<Position>, StorageError> {
    let rows = sqlx::query_as::<_, PositionRow>("SELECT * FROM positions WHERE status = 'Open'")
        .fetch_all(pool)
        .await?;

    let mut positions = Vec::new();

    for row in rows {
        let id = Uuid::parse_str(&row.id).map_err(|e| StorageError::UuidParse(e.to_string()))?;
        let asset_class = parse_asset_class(&row.asset_class);
        let asset = Asset::new(&row.symbol, asset_class, &row.quote_currency);
        let side = parse_side(&row.side);
        let quantity = parse_decimal(&row.quantity)?;
        let entry_price = parse_decimal(&row.entry_price)?;

        let mut pos = Position::open(asset, side, quantity, entry_price, row.opened_at)
            .map_err(|e| StorageError::DecimalParse(e.to_string()))?;

        pos.id = id;
        pos.current_price = parse_decimal(&row.current_price)?;

        positions.push(pos);
    }

    Ok(positions)
}

#[allow(dead_code)]
#[derive(sqlx::FromRow)]
struct PositionRow {
    id: String,
    symbol: String,
    asset_class: String,
    quote_currency: String,
    side: String,
    quantity: String,
    entry_price: String,
    current_price: String,
    exit_price: Option<String>,
    status: String,
    opened_at: i64,
    closed_at: Option<i64>,
}

fn parse_decimal(s: &str) -> Result<Decimal, StorageError> {
    Decimal::from_str(s).map_err(|e| StorageError::DecimalParse(e.to_string()))
}

fn parse_asset_class(s: &str) -> AssetClass {
    match s {
        "Forex" => AssetClass::Forex,
        "Crypto" => AssetClass::Crypto,
        "Equity" => AssetClass::Equity,
        "Bond" => AssetClass::Bond,
        "Index" => AssetClass::Index,
        "Commodity" => AssetClass::Commodity,
        _ => AssetClass::Equity,
    }
}

fn parse_side(s: &str) -> Side {
    match s {
        "Short" => Side::Short,
        _ => Side::Long,
    }
}
