use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    Long,
    Short,
}

impl Side {
    pub fn pnl_multiplier(&self) -> rust_decimal::Decimal {
        match self {
            Side::Long  =>  rust_decimal::Decimal::ONE,
            Side::Short => -rust_decimal::Decimal::ONE,
        }
    }
}

impl std::fmt::Display for Side {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Side::Long  => write!(f, "LONG"),
            Side::Short => write!(f, "SHORT"),
        }
    }
}
