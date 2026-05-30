use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use risk_core::candle::Candle;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MarketEvent {
    CandleClosed(Candle),
    PriceTick {
        symbol:       String,
        price:        Decimal,
        timestamp_ms: i64,
    },
    FeedDisconnected { source: String },
    FeedReconnected  { source: String },
}

impl MarketEvent {
    pub fn symbol(&self) -> Option<&str> {
        match self {
            MarketEvent::CandleClosed(c)          => Some(&c.symbol),
            MarketEvent::PriceTick { symbol, .. } => Some(symbol),
            MarketEvent::FeedDisconnected { .. }  => None,
            MarketEvent::FeedReconnected { .. }   => None,
        }
    }

    pub fn is_price_event(&self) -> bool {
        matches!(self, MarketEvent::CandleClosed(_) | MarketEvent::PriceTick { .. })
    }
}
