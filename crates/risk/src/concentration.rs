use std::collections::HashMap;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use portfolio::portfolio::Portfolio;
use crate::error::RiskError;

#[derive(Debug, Clone)]
pub struct ConcentrationResult {
    pub label:          String,
    pub notional:       Decimal,
    pub percentage:     Decimal,
    pub limit_breached: bool,
}

#[derive(Debug, Clone)]
pub struct ConcentrationReport {
    pub by_asset_class: Vec<ConcentrationResult>,
    pub by_symbol:      Vec<ConcentrationResult>,
    pub total_notional: Decimal,
    pub has_breaches:   bool,
}

const MAX_CLASS_CONCENTRATION:  &str = "0.40";
const MAX_SYMBOL_CONCENTRATION: &str = "0.30";

pub fn calculate_concentration(portfolio: &Portfolio) -> Result<ConcentrationReport, RiskError> {
    let open = portfolio.open_positions();
    if open.is_empty() { return Err(RiskError::EmptyPortfolio); }

    let total_notional: Decimal = open.iter().map(|p| p.notional_value()).sum();
    if total_notional == Decimal::ZERO {
        return Err(RiskError::DivisionByZero { context: "total notional is zero".to_string() });
    }

    let max_class  = MAX_CLASS_CONCENTRATION.parse::<Decimal>().unwrap();
    let max_symbol = MAX_SYMBOL_CONCENTRATION.parse::<Decimal>().unwrap();

    let mut class_map: HashMap<String, Decimal> = HashMap::new();
    for pos in &open {
        let label = format!("{:?}", pos.asset.asset_class);
        *class_map.entry(label).or_insert(Decimal::ZERO) += pos.notional_value();
    }

    let mut by_asset_class: Vec<ConcentrationResult> = class_map
        .into_iter()
        .map(|(label, notional)| {
            let percentage   = (notional / total_notional) * dec!(100);
            let pct_fraction = notional / total_notional;
            ConcentrationResult { limit_breached: pct_fraction > max_class, label, notional, percentage }
        })
        .collect();
    by_asset_class.sort_by(|a, b| b.notional.cmp(&a.notional));

    let mut symbol_map: HashMap<String, Decimal> = HashMap::new();
    for pos in &open {
        *symbol_map.entry(pos.asset.symbol.clone()).or_insert(Decimal::ZERO) += pos.notional_value();
    }

    let mut by_symbol: Vec<ConcentrationResult> = symbol_map
        .into_iter()
        .map(|(label, notional)| {
            let percentage   = (notional / total_notional) * dec!(100);
            let pct_fraction = notional / total_notional;
            ConcentrationResult { limit_breached: pct_fraction > max_symbol, label, notional, percentage }
        })
        .collect();
    by_symbol.sort_by(|a, b| b.notional.cmp(&a.notional));

    let has_breaches = by_asset_class.iter().any(|r| r.limit_breached)
        || by_symbol.iter().any(|r| r.limit_breached);

    Ok(ConcentrationReport { by_asset_class, by_symbol, total_notional, has_breaches })
}

#[cfg(test)]
mod tests {
    use super::*;
    use portfolio::position::Position;
    use portfolio::side::Side;
    use risk_core::asset::{Asset, AssetClass};
    use rust_decimal_macros::dec;

    #[test]
    fn test_concentration_by_class() {
        let mut port = Portfolio::new();
        port.add_position(Position::open(
            Asset::new("BTCUSDT", AssetClass::Crypto, "USDT"),
            Side::Long, dec!(1.0), dec!(80000), 1000,
        ).unwrap());
        port.add_position(Position::open(
            Asset::new("AAPL", AssetClass::Equity, "USD"),
            Side::Long, dec!(100.0), dec!(200), 1000,
        ).unwrap());
        let report = calculate_concentration(&port).unwrap();
        assert!(report.has_breaches);
        let crypto = report.by_asset_class.iter().find(|r| r.label == "Crypto").unwrap();
        assert!(crypto.limit_breached);
    }

    #[test]
    fn test_empty_portfolio_error() {
        let port = Portfolio::new();
        assert!(calculate_concentration(&port).is_err());
    }
}
