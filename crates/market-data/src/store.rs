use std::collections::HashMap;
use rust_decimal::Decimal;
use risk_core::candle::Candle;
use risk_core::timeframe::Timeframe;
use crate::error::MarketDataError;
use crate::event::MarketEvent;
use crate::history::PriceHistory;

type StoreKey = (String, Timeframe);

#[derive(Debug, Default)]
pub struct MarketStore {
    histories: HashMap<StoreKey, PriceHistory>,
}

impl MarketStore {
    pub fn new() -> Self { Self::default() }

    pub fn process_event(&mut self, event: MarketEvent) -> Result<(), MarketDataError> {
        match event {
            MarketEvent::CandleClosed(candle) => self.ingest_candle(candle),
            _ => Ok(()),
        }
    }

    pub fn ingest_candle(&mut self, candle: Candle) -> Result<(), MarketDataError> {
        let key = (candle.symbol.clone(), candle.timeframe);
        let history = self.histories
            .entry(key)
            .or_insert_with(|| PriceHistory::new(&candle.symbol, candle.timeframe));
        history.push(candle)
    }

    pub fn latest_price(&self, symbol: &str) -> Option<Decimal> {
        let preferred = [
            Timeframe::Minute1, Timeframe::Minute5, Timeframe::Minute15,
            Timeframe::Minute30, Timeframe::Hour1, Timeframe::Hour4, Timeframe::Day1,
        ];
        for tf in &preferred {
            let key = (symbol.to_string(), *tf);
            if let Some(history) = self.histories.get(&key) {
                if let Some(price) = history.latest_price() {
                    return Some(price);
                }
            }
        }
        None
    }

    pub fn history(
        &self,
        symbol:    &str,
        timeframe: Timeframe,
    ) -> Result<&PriceHistory, MarketDataError> {
        let key = (symbol.to_string(), timeframe);
        self.histories
            .get(&key)
            .ok_or_else(|| MarketDataError::NoHistoryFound(symbol.to_string()))
    }

    pub fn tracked_symbols(&self) -> Vec<&str> {
        let mut symbols: Vec<&str> = self.histories.keys().map(|(s, _)| s.as_str()).collect();
        symbols.dedup();
        symbols
    }

    pub fn bucket_count(&self) -> usize { self.histories.len() }
}
