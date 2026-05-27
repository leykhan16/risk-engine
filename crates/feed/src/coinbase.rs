// crates/feed/src/coinbase.rs

use serde::{Deserialize, Serialize};

/// Subscription message we send TO Coinbase to start receiving data
#[derive(Debug, Serialize)]
pub struct SubscribeMessage {
    #[serde(rename = "type")]
    pub msg_type: String,
    pub product_ids: Vec<String>,
    pub channels: Vec<String>,
}

impl SubscribeMessage {
    pub fn new(product_ids: Vec<String>) -> Self {
        Self {
            msg_type: "subscribe".to_string(),
            product_ids,
            channels: vec!["ticker".to_string()],
        }
    }
}

/// A ticker message FROM Coinbase — real-time price update
#[derive(Debug, Deserialize)]
pub struct CoinbaseTicker {
    #[serde(rename = "type")]
    pub msg_type: String,

    pub product_id: String,

    /// Current price as a string e.g. "42350.50"
    pub price: Option<String>,

    /// 24h open price
    pub open_24h: Option<String>,

    /// 24h high
    pub high_24h: Option<String>,

    /// 24h low
    pub low_24h: Option<String>,

    /// 24h volume
    pub volume_24h: Option<String>,

    /// Unix timestamp e.g. "2024-01-01T00:00:00.000000Z"
    pub time: Option<String>,
}
