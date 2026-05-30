use thiserror::Error;

#[derive(Debug, Error)]
pub enum RiskError {
    #[error("Insufficient price history for '{symbol}': need {needed}, have {available}")]
    InsufficientHistory { symbol: String, needed: usize, available: usize },

    #[error("No open positions in portfolio")]
    EmptyPortfolio,

    #[error("Invalid confidence level: {0} — must be between 0 and 1")]
    InvalidConfidenceLevel(f64),

    #[error("Division by zero in risk calculation: {context}")]
    DivisionByZero { context: String },
}
