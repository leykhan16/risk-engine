use std::collections::VecDeque;
use rust_decimal::Decimal;
use risk_core::candle::Candle;
use risk_core::timeframe::Timeframe;
use crate::error::MarketDataError;

const DEFAULT_CAPACITY: usize = 500;

#[derive(Debug, Clone)]
pub struct PriceHistory {
    pub symbol:    String,
    pub timeframe: Timeframe,
    capacity:      usize,
    candles:       VecDeque<Candle>,
}

impl PriceHistory {
    pub fn new(symbol: impl Into<String>, timeframe: Timeframe) -> Self {
        Self::with_capacity(symbol, timeframe, DEFAULT_CAPACITY)
    }

    pub fn with_capacity(
        symbol:   impl Into<String>,
        timeframe: Timeframe,
        capacity:  usize,
    ) -> Self {
        Self {
            symbol:   symbol.into(),
            timeframe,
            capacity,
            candles:  VecDeque::with_capacity(capacity),
        }
    }

    pub fn push(&mut self, candle: Candle) -> Result<(), MarketDataError> {
        if candle.symbol != self.symbol {
            return Err(MarketDataError::SymbolMismatch {
                expected: self.symbol.clone(),
                got:      candle.symbol.clone(),
            });
        }
        if candle.timeframe != self.timeframe {
            return Err(MarketDataError::TimeframeMismatch {
                expected: self.timeframe,
                got:      candle.timeframe,
            });
        }
        if self.candles.len() == self.capacity {
            self.candles.pop_front();
        }
        self.candles.push_back(candle);
        Ok(())
    }

    pub fn latest(&self) -> Option<&Candle> { self.candles.back() }
    pub fn latest_price(&self) -> Option<Decimal> { self.latest().map(|c| c.close) }
    pub fn candles(&self) -> &VecDeque<Candle> { &self.candles }
    pub fn len(&self) -> usize { self.candles.len() }
    pub fn is_empty(&self) -> bool { self.candles.is_empty() }

    pub fn last_n_closes(&self, n: usize) -> Vec<Decimal> {
        self.candles
            .iter()
            .rev()
            .take(n)
            .map(|c| c.close)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect()
    }
}
