use risk_core::timeframe::Timeframe;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MarketDataError {
    #[error("Symbol mismatch: expected '{expected}', got '{got}'")]
    SymbolMismatch { expected: String, got: String },

    #[error("Timeframe mismatch: expected '{expected}', got '{got}'")]
    TimeframeMismatch { expected: Timeframe, got: Timeframe },

    #[error("No price history available for symbol: {0}")]
    NoHistoryFound(String),

    #[error("Insufficient data: need {needed} candles, have {available}")]
    InsufficientData { needed: usize, available: usize },
}
