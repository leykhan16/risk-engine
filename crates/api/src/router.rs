// crates/api/src/router.rs

use crate::handlers::{
    close_position, get_portfolio, get_position, get_price, get_risk_report, health,
};
use crate::state::AppState;
use axum::{
    Router,
    routing::{get, post},
};
use tower_http::cors::{Any, CorsLayer};

pub fn build_router(state: AppState) -> Router {
    Router::new()
        // Health
        .route("/health", get(health))
        // Portfolio
        .route("/portfolio", get(get_portfolio))
        .route("/portfolio/:id", get(get_position))
        .route("/portfolio/close", post(close_position))
        // Market data
        .route("/market/price/:symbol", get(get_price))
        // Risk
        .route("/risk/report", get(get_risk_report))
        // CORS — allow all origins for development
        .layer(CorsLayer::new().allow_origin(Any))
        // Inject shared state into all handlers
        .with_state(state)
}
