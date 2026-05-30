use rust_decimal::Decimal;
use crate::error::RiskError;

#[derive(Debug, Clone)]
pub struct DrawdownResult {
    pub max_drawdown_pct:     f64,
    pub max_drawdown_amt:     Decimal,
    pub peak_value:           Decimal,
    pub trough_value:         Decimal,
    pub current_drawdown_pct: f64,
}

pub fn calculate_max_drawdown(values: &[Decimal]) -> Result<DrawdownResult, RiskError> {
    if values.len() < 2 {
        return Err(RiskError::InsufficientHistory {
            symbol: "portfolio".to_string(), needed: 2, available: values.len(),
        });
    }

    let mut peak          = values[0];
    let mut max_dd        = 0.0_f64;
    let mut peak_at_mdd   = values[0];
    let mut trough_at_mdd = values[0];

    for &value in values.iter() {
        if value > peak { peak = value; }

        let peak_f64  = peak.to_string().parse::<f64>().unwrap_or(0.0);
        let value_f64 = value.to_string().parse::<f64>().unwrap_or(0.0);
        let drawdown  = if peak_f64 > 0.0 { (value_f64 - peak_f64) / peak_f64 } else { 0.0 };

        if drawdown < max_dd {
            max_dd        = drawdown;
            peak_at_mdd   = peak;
            trough_at_mdd = value;
        }
    }

    let last      = *values.last().unwrap();
    let last_f64  = last.to_string().parse::<f64>().unwrap_or(0.0);
    let peak_f64  = peak.to_string().parse::<f64>().unwrap_or(0.0);
    let current_dd = if peak_f64 > 0.0 { (last_f64 - peak_f64) / peak_f64 } else { 0.0 };

    Ok(DrawdownResult {
        max_drawdown_pct:     max_dd,
        max_drawdown_amt:     peak_at_mdd - trough_at_mdd,
        peak_value:           peak_at_mdd,
        trough_value:         trough_at_mdd,
        current_drawdown_pct: current_dd,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_max_drawdown() {
        let values = vec![dec!(80), dec!(100), dec!(90), dec!(72), dec!(85)];
        let result = calculate_max_drawdown(&values).unwrap();
        assert!((result.max_drawdown_pct - (-0.28)).abs() < 1e-6);
        assert_eq!(result.peak_value,   dec!(100));
        assert_eq!(result.trough_value, dec!(72));
    }

    #[test]
    fn test_no_drawdown() {
        let values = vec![dec!(100), dec!(110), dec!(120), dec!(130)];
        let result = calculate_max_drawdown(&values).unwrap();
        assert_eq!(result.max_drawdown_pct, 0.0);
    }

    #[test]
    fn test_insufficient_data() {
        assert!(calculate_max_drawdown(&[dec!(100)]).is_err());
    }
}
