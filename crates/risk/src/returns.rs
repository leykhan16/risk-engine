use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use crate::error::RiskError;

pub fn calculate_returns(prices: &[Decimal]) -> Result<Vec<f64>, RiskError> {
    if prices.len() < 2 {
        return Err(RiskError::InsufficientHistory {
            symbol:    "unknown".to_string(),
            needed:    2,
            available: prices.len(),
        });
    }
    let returns = prices
        .windows(2)
        .map(|w| {
            let prev = w[0].to_f64().unwrap_or(0.0);
            let curr = w[1].to_f64().unwrap_or(0.0);
            if prev == 0.0 { 0.0 } else { (curr - prev) / prev }
        })
        .collect();
    Ok(returns)
}

pub fn percentile(returns: &mut [f64], pct: f64) -> f64 {
    returns.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let index = ((pct / 100.0) * returns.len() as f64).floor() as usize;
    let index = index.min(returns.len() - 1);
    returns[index]
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_returns_calculation() {
        let prices = vec![dec!(100), dec!(110), dec!(99), dec!(108)];
        let returns = calculate_returns(&prices).unwrap();
        assert_eq!(returns.len(), 3);
        assert!((returns[0] - 0.10).abs() < 1e-10);
        assert!(returns[1] < 0.0);
    }

    #[test]
    fn test_percentile() {
        let mut returns = vec![0.02, -0.03, 0.04, -0.05, -0.01];
        let p5 = percentile(&mut returns, 5.0);
        assert!(p5 < 0.0);
    }

    #[test]
    fn test_insufficient_data() {
        let prices = vec![dec!(100)];
        assert!(calculate_returns(&prices).is_err());
    }
}
