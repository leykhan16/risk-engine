use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Price {
    pub symbol: String,
    pub value: Decimal,
    pub timestamp_ms: i64,
}

impl Price {
    pub fn new(
        symbol: impl Into<String>,
        value: Decimal,
        timestamp_ms: i64,
    ) -> Result<Self, PriceError> {
        if value <= Decimal::ZERO {
            return Err(PriceError::NonPositiveValue(value));
        }
        Ok(Self { symbol: symbol.into(), value, timestamp_ms })
    }

    pub fn scale(&self) -> u32 {
        self.value.scale()
    }
}

#[derive(Debug, PartialEq)]
pub enum PriceError {
    NonPositiveValue(Decimal),
}

impl std::fmt::Display for PriceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PriceError::NonPositiveValue(v) => {
                write!(f, "Price value must be positive, got: {}", v)
            }
        }
    }
}

impl std::error::Error for PriceError {}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_valid_price() {
        let p = Price::new("BTCUSDT", dec!(42350.50), 1700000000000);
        assert!(p.is_ok());
    }

    #[test]
    fn test_zero_price_rejected() {
        let p = Price::new("BTCUSDT", dec!(0), 1700000000000);
        assert!(p.is_err());
    }

    #[test]
    fn test_negative_price_rejected() {
        let p = Price::new("EURUSD", dec!(-1.05), 1700000000000);
        assert!(p.is_err());
    }

    #[test]
    fn test_decimal_precision() {
        let p = Price::new("EURUSD", dec!(0.1) + dec!(0.2), 1700000000000);
        assert_eq!(p.unwrap().value, dec!(0.3));
    }
}
