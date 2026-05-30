use rust_decimal::Decimal;
use uuid::Uuid;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PortfolioError {
    #[error("Invalid quantity: {0} — must be positive")]
    InvalidQuantity(Decimal),

    #[error("Invalid price: {0} — must be positive")]
    InvalidPrice(Decimal),

    #[error("Position {0} is already closed")]
    PositionAlreadyClosed(Uuid),

    #[error("Position {0} not found")]
    PositionNotFound(Uuid),

    #[error("No open position for symbol: {0}")]
    NoOpenPosition(String),

    #[error("Insufficient data for calculation: {0}")]
    InsufficientData(String),
}
