use rust_decimal::Decimal;
use rust_decimal::prelude::FromPrimitive;
use market_data::store::MarketStore;
use risk_core::timeframe::Timeframe;
use crate::error::RiskError;
use crate::returns::{calculate_returns, percentile};

pub struct VarConfig {
    pub confidence:    f64,
    pub lookback_days: usize,
    pub horizon_days:  u32,
}

impl Default for VarConfig {
    fn default() -> Self {
        Self { confidence: 0.95, lookback_days: 252, horizon_days: 1 }
    }
}

#[derive(Debug, Clone)]
pub struct VarResult {
    pub symbol:         String,
    pub position_value: Decimal,
    pub var_amount:     Decimal,
    pub var_percent:    f64,
    pub confidence:     f64,
    pub lookback_days:  usize,
}

pub fn calculate_var(
    symbol:         &str,
    position_value: Decimal,
    store:          &MarketStore,
    config:         &VarConfig,
) -> Result<VarResult, RiskError> {
    if config.confidence <= 0.0 || config.confidence >= 1.0 {
        return Err(RiskError::InvalidConfidenceLevel(config.confidence));
    }

    let history = store.history(symbol, Timeframe::Day1)
        .map_err(|_| RiskError::InsufficientHistory {
            symbol: symbol.to_string(), needed: config.lookback_days, available: 0,
        })?;

    let closes = history.last_n_closes(config.lookback_days + 1);

    if closes.len() < config.lookback_days {
        return Err(RiskError::InsufficientHistory {
            symbol: symbol.to_string(), needed: config.lookback_days, available: closes.len(),
        });
    }

    let mut returns      = calculate_returns(&closes)?;
    let loss_percentile  = (1.0 - config.confidence) * 100.0;
    let worst_return     = percentile(&mut returns, loss_percentile);
    let horizon_scalar   = (config.horizon_days as f64).sqrt();
    let var_percent      = worst_return * horizon_scalar;
    let var_amount       = position_value
        * Decimal::from_f64(var_percent.abs()).unwrap_or(Decimal::ZERO);

    Ok(VarResult {
        symbol:         symbol.to_string(),
        position_value,
        var_amount,
        var_percent,
        confidence:     config.confidence,
        lookback_days:  closes.len() - 1,
    })
}
