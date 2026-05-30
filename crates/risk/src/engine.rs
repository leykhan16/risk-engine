use rust_decimal::Decimal;
use market_data::store::MarketStore;
use portfolio::portfolio::Portfolio;
use crate::concentration::{calculate_concentration, ConcentrationReport};
use crate::drawdown::{calculate_max_drawdown, DrawdownResult};
use crate::var::{calculate_var, VarConfig, VarResult};

#[derive(Debug)]
pub struct RiskReport {
    pub timestamp_ms:   i64,
    pub total_value:    Decimal,
    pub unrealised_pnl: Decimal,
    pub var_results:    Vec<VarResult>,
    pub portfolio_var:  Decimal,
    pub drawdown:       Option<DrawdownResult>,
    pub concentration:  Option<ConcentrationReport>,
    pub risk_score:     RiskScore,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RiskScore {
    Green,
    Amber,
    Red,
}

pub struct RiskEngine {
    var_config: VarConfig,
}

impl RiskEngine {
    pub fn new() -> Self {
        Self { var_config: VarConfig::default() }
    }

    pub fn assess(
        &self,
        portfolio:    &Portfolio,
        store:        &MarketStore,
        timestamp_ms: i64,
    ) -> RiskReport {
        let open           = portfolio.open_positions();
        let total_value    = portfolio.total_market_value();
        let unrealised_pnl = portfolio.total_unrealised_pnl();

        let var_results: Vec<VarResult> = open
            .iter()
            .filter_map(|pos| {
                calculate_var(&pos.asset.symbol, pos.market_value(), store, &self.var_config).ok()
            })
            .collect();

        let portfolio_var: Decimal = var_results.iter().map(|v| v.var_amount).sum();

        let drawdown = if open.len() >= 2 {
            let values: Vec<Decimal> = open.iter().map(|p| p.market_value()).collect();
            calculate_max_drawdown(&values).ok()
        } else {
            None
        };

        let concentration = calculate_concentration(portfolio).ok();
        let risk_score    = self.score(&var_results, &concentration, total_value);

        RiskReport {
            timestamp_ms, total_value, unrealised_pnl,
            var_results, portfolio_var, drawdown, concentration, risk_score,
        }
    }

    fn score(
        &self,
        var_results:   &[VarResult],
        concentration: &Option<ConcentrationReport>,
        total_value:   Decimal,
    ) -> RiskScore {
        if let Some(report) = concentration {
            if report.has_breaches { return RiskScore::Red; }
        }
        if total_value > Decimal::ZERO {
            let total_var: Decimal = var_results.iter().map(|v| v.var_amount).sum();
            let var_ratio = total_var / total_value;
            if var_ratio > "0.10".parse::<Decimal>().unwrap() { return RiskScore::Red; }
            if var_ratio > "0.05".parse::<Decimal>().unwrap() { return RiskScore::Amber; }
        }
        RiskScore::Green
    }
}

impl Default for RiskEngine {
    fn default() -> Self { Self::new() }
}
