// crates/feed/src/error.rs

use thiserror::Error;

#[derive(Debug, Error)]
pub enum FeedError {
    #[error("WebSocket connection error: {0}")]
    ConnectionError(String),

    #[error("Failed to parse message: {0}")]
    ParseError(String),

    #[error("Failed to build candle: {0}")]
    CandleError(String),

    #[error("Feed disconnected unexpectedly")]
    Disconnected,
}
