// crates/feed/src/websocket.rs

use crate::coinbase::SubscribeMessage;
use crate::coinbase_parser::{parse_coinbase_ticker, ticker_to_candle};
use crate::error::FeedError;
use futures_util::{SinkExt, StreamExt};
use market_data::store::MarketStore;
use risk_core::timeframe::Timeframe;
use tokio_tungstenite::{connect_async, tungstenite::Message};

pub struct StreamConfig {
    pub product_id: String,
    pub timeframe: Timeframe,
}

impl StreamConfig {
    pub fn new(product_id: impl Into<String>, timeframe: Timeframe) -> Self {
        Self {
            product_id: product_id.into().to_uppercase(),
            timeframe,
        }
    }
}

pub async fn run_feed(
    configs: Vec<StreamConfig>,
    store: std::sync::Arc<tokio::sync::Mutex<MarketStore>>,
) -> Result<(), FeedError> {
    let url = "wss://advanced-trade-ws.coinbase.com";

    println!("Connecting to Coinbase: {}", url);

    let (ws_stream, _) = connect_async(url)
        .await
        .map_err(|e| FeedError::ConnectionError(e.to_string()))?;

    println!("Connected. Subscribing to products...");

    let (mut write, mut read) = ws_stream.split();

    let product_ids: Vec<String> = configs.iter().map(|c| c.product_id.clone()).collect();

    let sub_msg = SubscribeMessage::new(product_ids.clone());
    let sub_json =
        serde_json::to_string(&sub_msg).map_err(|e| FeedError::ParseError(e.to_string()))?;

    write
        .send(Message::Text(sub_json.into()))
        .await
        .map_err(|e| FeedError::ConnectionError(e.to_string()))?;

    println!("Subscribed to: {:?}", product_ids);
    println!("Waiting for price updates...\n");

    while let Some(msg) = read.next().await {
        let msg = match msg {
            Ok(m) => m,
            Err(e) => {
                eprintln!("WebSocket error: {}", e);
                return Err(FeedError::Disconnected);
            }
        };

        if let Message::Text(text) = msg {
            match parse_coinbase_ticker(&text) {
                Ok(Some(ticker)) => {
                    let config = configs.iter().find(|c| c.product_id == ticker.product_id);

                    let timeframe = config.map(|c| c.timeframe).unwrap_or(Timeframe::Minute1);

                    match ticker_to_candle(&ticker, timeframe) {
                        Ok(candle) => {
                            println!(
                                "Tick  {:>8}  close={:<12}  {}",
                                candle.symbol,
                                candle.close,
                                if candle.is_bullish() { "▲" } else { "▼" }
                            );

                            let mut store = store.lock().await;
                            if let Err(e) = store.ingest_candle(candle) {
                                eprintln!("Ingest error: {}", e);
                            }
                        }
                        Err(e) => eprintln!("Candle error: {}", e),
                    }
                }
                Ok(None) => {}
                Err(e) => eprintln!("Parse error: {}", e),
            }
        }
    }

    Ok(())
}
