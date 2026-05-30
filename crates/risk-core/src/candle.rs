use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use crate::timeframe::Timeframe;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Candle {
    pub symbol:       String,
    pub timeframe:    Timeframe,
    pub open:         Decimal,
    pub high:         Decimal,
    pub low:          Decimal,
    pub close:        Decimal,
    pub volume:       Decimal,
    pub timestamp_ms: i64,
}

impl Candle {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        symbol:       impl Into<String>,
        timeframe:    Timeframe,
        open:         Decimal,
        high:         Decimal,
        low:          Decimal,
        close:        Decimal,
        volume:       Decimal,
        timestamp_ms: i64,
    ) -> Result<Self, CandleError> {
        for (name, val) in [("open", open), ("high", high), ("low", low), ("close", close)] {
            if val <= Decimal::ZERO {
                return Err(CandleError::NonPositivePrice { field: name, value: val });
            }
        }
        if volume < Decimal::ZERO {
            return Err(CandleError::NegativeVolume(volume));
        }
        if high < open || high < close || high < low {
            return Err(CandleError::InvalidHighLow { high, low });
        }
        if low > open || low > close || low > high {
            return Err(CandleError::InvalidHighLow { high, low });
        }
        Ok(Self { symbol: symbol.into(), timeframe, open, high, low, close, volume, timestamp_ms })
    }

    pub fn range(&self) -> Decimal { self.high - self.low }
    pub fn body(&self) -> Decimal { (self.close - self.open).abs() }
    pub fn is_bullish(&self) -> bool { self.close > self.open }
    pub fn is_bearish(&self) -> bool { self.close < self.open }
    pub fn midpoint(&self) -> Decimal { (self.high + self.low) / Decimal::TWO }
    pub fn typical_price(&self) -> Decimal {
        (self.high + self.low + self.close) / Decimal::from(3)
    }
}

#[derive(Debug, PartialEq)]
pub enum CandleError {
    NonPositivePrice { field: &'static str, value: Decimal },
    NegativeVolume(Decimal),
    InvalidHighLow { high: Decimal, low: Decimal },
}

impl std::fmt::Display for CandleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CandleError::NonPositivePrice { field, value } =>
                write!(f, "Field '{}' must be positive, got: {}", field, value),
            CandleError::NegativeVolume(v) =>
                write!(f, "Volume cannot be negative, got: {}", v),
            CandleError::InvalidHighLow { high, low } =>
                write!(f, "Invalid candle: high ({}) must be >= low ({})", high, low),
        }
    }
}

impl std::error::Error for CandleError {}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn sample_candle() -> Candle {
        Candle::new("BTCUSDT", Timeframe::Hour1,
            dec!(42000.00), dec!(42850.00), dec!(41750.00),
            dec!(42500.00), dec!(1245.75), 1700000000000).unwrap()
    }

    #[test]
    fn test_valid_candle() {
        let c = sample_candle();
        assert_eq!(c.symbol, "BTCUSDT");
        assert!(c.is_bullish());
    }

    #[test]
    fn test_derived_metrics() {
        let c = sample_candle();
        assert_eq!(c.range(), dec!(1100.00));
        assert_eq!(c.body(), dec!(500.00));
        assert_eq!(c.midpoint(), dec!(42300.00));
    }

    #[test]
    fn test_bearish_candle() {
        let c = Candle::new("EURUSD", Timeframe::Day1,
            dec!(1.0900), dec!(1.0950), dec!(1.0820),
            dec!(1.0830), dec!(50000), 1700000000000).unwrap();
        assert!(c.is_bearish());
    }

    #[test]
    fn test_invalid_high_rejected() {
        let c = Candle::new("AAPL", Timeframe::Day1,
            dec!(150.00), dec!(148.00), dec!(147.00),
            dec!(149.00), dec!(1000000), 1700000000000);
        assert!(c.is_err());
    }

    #[test]
    fn test_negative_volume_rejected() {
        let c = Candle::new("BTCUSDT", Timeframe::Minute5,
            dec!(42000), dec!(42100), dec!(41900),
            dec!(42050), dec!(-1), 1700000000000);
        assert!(c.is_err());
    }
}
