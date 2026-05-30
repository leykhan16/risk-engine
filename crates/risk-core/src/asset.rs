use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AssetClass {
    Forex,
    Crypto,
    Equity,
    Bond,
    Index,
    Commodity,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Asset {
    pub symbol: String,
    pub asset_class: AssetClass,
    pub quote_currency: String,
}

impl Asset {
    pub fn new(
        symbol: impl Into<String>,
        asset_class: AssetClass,
        quote_currency: impl Into<String>,
    ) -> Self {
        Self {
            symbol: symbol.into(),
            asset_class,
            quote_currency: quote_currency.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_asset() {
        let btc = Asset::new("BTCUSDT", AssetClass::Crypto, "USDT");
        assert_eq!(btc.symbol, "BTCUSDT");
        assert_eq!(btc.asset_class, AssetClass::Crypto);
        assert_eq!(btc.quote_currency, "USDT");
    }

    #[test]
    fn test_asset_clone() {
        let aapl = Asset::new("AAPL", AssetClass::Equity, "USD");
        let aapl2 = aapl.clone();
        assert_eq!(aapl.symbol, aapl2.symbol);
    }
}
