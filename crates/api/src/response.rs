// crates/api/src/response.rs

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Standard API envelope — all responses wrapped in this
#[derive(Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn err(msg: impl Into<String>) -> ApiResponse<()> {
        ApiResponse {
            success: false,
            data: None,
            error: Some(msg.into()),
        }
    }
}

/// Position summary for API responses
#[derive(Serialize)]
pub struct PositionResponse {
    pub id: Uuid,
    pub symbol: String,
    pub asset_class: String,
    pub side: String,
    pub quantity: Decimal,
    pub entry_price: Decimal,
    pub current_price: Decimal,
    pub market_value: Decimal,
    pub unrealised_pnl: Decimal,
    pub pnl_percent: Decimal,
    pub status: String,
}

/// Portfolio summary for API responses
#[derive(Serialize)]
pub struct PortfolioResponse {
    pub positions: Vec<PositionResponse>,
    pub total_market_value: Decimal,
    pub total_unrealised_pnl: Decimal,
    pub total_realised_pnl: Decimal,
    pub open_position_count: usize,
}

/// Risk report for API responses
#[derive(Serialize)]
pub struct RiskReportResponse {
    pub total_value: Decimal,
    pub unrealised_pnl: Decimal,
    pub portfolio_var: Decimal,
    pub risk_score: String,
    pub concentration: Vec<ConcentrationResponse>,
    pub has_breaches: bool,
}

#[derive(Serialize)]
pub struct ConcentrationResponse {
    pub label: String,
    pub notional: Decimal,
    pub percentage: Decimal,
    pub limit_breached: bool,
}

/// Price response
#[derive(Serialize)]
pub struct PriceResponse {
    pub symbol: String,
    pub price: Decimal,
}

/// Health check response
#[derive(Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
}

/// Close position request body
#[derive(Deserialize)]
pub struct ClosePositionRequest {
    pub position_id: Uuid,
    pub exit_price: Decimal,
}
