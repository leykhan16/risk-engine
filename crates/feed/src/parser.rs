// crates/feed/src/coinbase_parser.rs

use crate::coinbase::CoinbaseTicker;
use crate::error::FeedError;
use risk_core::candle::Candle;
use risk_core::timeframe::Timeframe;
use rust_decimal::Decimal;
use std::str::FromStr;

/// Parse a raw Coinbase WebSocket JSON string.
/// Returns a price tick if valid, None if not a ticker message.
pub fn parse_coinbase_ticker(raw: &str) -> Result<Option<CoinbaseTicker>, FeedError> {
    // Deserialize — if it fails it's probably a subscriptions/heartbeat message
    let ticker: CoinbaseTicker = match serde_json::from_str(raw) {
        Ok(t) => t,
        Err(_) => return Ok(None),
    };

    // Only process ticker messages with a price
    if ticker.msg_type != "ticker" || ticker.price.is_none() {
        return Ok(None);
    }

    Ok(Some(ticker))
}

/// Convert a Coinbase ticker into a synthetic OHLCV candle.
///
/// Coinbase tickers don't give us candles directly — they give
/// us the current price plus 24h stats. We build a candle from
/// the 24h high/low/open and the current price as close.
/// This is good enough for risk calculations.
pub fn ticker_to_candle(
    ticker: &CoinbaseTicker,
    timeframe: Timeframe,
) -> Result<Candle, FeedError> {
    let parse = |s: &Option<String>, field: &str| -> Result<Decimal, FeedError> {
        s.as_ref()
            .ok_or_else(|| FeedError::ParseError(format!("missing field: {}", field)))
            .and_then(|v| Decimal::from_str(v).map_err(|e| FeedError::ParseError(e.to_string())))
    };

    let close = parse(&ticker.price, "price")?;
    let open = parse(&ticker.open_24h, "open_24h")?;
    let high = parse(&ticker.high_24h, "high_24h")?;
    let low = parse(&ticker.low_24h, "low_24h")?;
    let volume = parse(&ticker.volume_24h, "volume_24h")?;

    // Coinbase product IDs use dashes: "BTC-USD"
    // We normalise to "BTCUSD" to match our internal convention
    let symbol = ticker.product_id.replace('-', "");

    // Timestamp — use current time in ms
    let timestamp_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;

    Candle::new(
        symbol,
        timeframe,
        open,
        high,
        low,
        close,
        volume,
        timestamp_ms,
    )
    .map_err(|e| FeedError::CandleError(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_ticker() {
        let raw = r#"{
            "type": "ticker",
            "product_id": "BTC-USD",
            "price": "42500.00",
            "open_24h": "41000.00",
            "high_24h": "43000.00",
            "low_24h":  "40500.00",
            "volume_24h": "12345.67",
            "time": "2024-01-01T00:00:00.000000Z"
        }"#;

        let result = parse_coinbase_ticker(raw).unwrap();
        assert!(result.is_some());

        let ticker = result.unwrap();
        assert_eq!(ticker.product_id, "BTC-USD");
    }

    #[test]
    fn test_ignore_non_ticker() {
        let raw = r#"{"type": "subscriptions", "channels": []}"#;
        let result = parse_coinbase_ticker(raw).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_ticker_to_candle() {
        let raw = r#"{
            "type": "ticker",
            "product_id": "BTC-USD",
            "price": "42500.00",
            "open_24h": "41000.00",
            "high_24h": "43000.00",
            "low_24h":  "40500.00",
            "volume_24h": "12345.67",
            "time": "2024-01-01T00:00:00.000000Z"
        }"#;

        let ticker = parse_coinbase_ticker(raw).unwrap().unwrap();
        let candle = ticker_to_candle(&ticker, Timeframe::Minute1).unwrap();

        assert_eq!(candle.symbol, "BTCUSD");
        assert!(candle.is_bullish()); // close 42500 > open 41000
    }
}
