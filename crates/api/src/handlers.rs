// crates/api/src/handlers.rs

use crate::response::{
    ApiResponse, ClosePositionRequest, ConcentrationResponse, HealthResponse, PortfolioResponse,
    PositionResponse, PriceResponse, RiskReportResponse,
};
use crate::state::AppState;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use storage::position_repo::save_position;
use uuid::Uuid;

/// GET /health
pub async fn health() -> Json<ApiResponse<HealthResponse>> {
    Json(ApiResponse::ok(HealthResponse {
        status: "ok".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    }))
}

/// GET /portfolio
pub async fn get_portfolio(State(state): State<AppState>) -> Json<ApiResponse<PortfolioResponse>> {
    let port = state.portfolio.lock().await;
    let summary = port.summary();

    let positions: Vec<PositionResponse> = port
        .open_positions()
        .iter()
        .map(|p| PositionResponse {
            id: p.id,
            symbol: p.asset.symbol.clone(),
            asset_class: format!("{:?}", p.asset.asset_class),
            side: format!("{:?}", p.side),
            quantity: p.quantity,
            entry_price: p.entry_price,
            current_price: p.current_price,
            market_value: p.market_value(),
            unrealised_pnl: p.unrealised_pnl(),
            pnl_percent: p.pnl_percent(),
            status: format!("{:?}", p.status),
        })
        .collect();

    Json(ApiResponse::ok(PortfolioResponse {
        positions,
        total_market_value: summary.total_market_value,
        total_unrealised_pnl: summary.total_unrealised_pnl,
        total_realised_pnl: summary.total_realised_pnl,
        open_position_count: summary.open_position_count,
    }))
}

/// GET /portfolio/:id
pub async fn get_position(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<PositionResponse>>, (StatusCode, Json<ApiResponse<()>>)> {
    let port = state.portfolio.lock().await;

    match port.get_position(id) {
        Some(p) => Ok(Json(ApiResponse::ok(PositionResponse {
            id: p.id,
            symbol: p.asset.symbol.clone(),
            asset_class: format!("{:?}", p.asset.asset_class),
            side: format!("{:?}", p.side),
            quantity: p.quantity,
            entry_price: p.entry_price,
            current_price: p.current_price,
            market_value: p.market_value(),
            unrealised_pnl: p.unrealised_pnl(),
            pnl_percent: p.pnl_percent(),
            status: format!("{:?}", p.status),
        }))),
        None => Err((
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<()>::err(format!("Position {} not found", id))),
        )),
    }
}

/// POST /portfolio/close
pub async fn close_position(
    State(state): State<AppState>,
    Json(req): Json<ClosePositionRequest>,
) -> Result<Json<ApiResponse<String>>, (StatusCode, Json<ApiResponse<()>>)> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;

    let mut port = state.portfolio.lock().await;

    match port.close_position(req.position_id, req.exit_price, now) {
        Ok(_) => {
            // Persist the closed position to database
            if let Some(pos) = port.get_position(req.position_id) {
                let _ = save_position(&state.pool, pos).await;
            }
            Ok(Json(ApiResponse::ok(format!(
                "Position {} closed at {}",
                req.position_id, req.exit_price
            ))))
        }
        Err(e) => Err((
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<()>::err(e.to_string())),
        )),
    }
}

/// GET /market/price/:symbol
pub async fn get_price(
    State(state): State<AppState>,
    Path(symbol): Path<String>,
) -> Result<Json<ApiResponse<PriceResponse>>, (StatusCode, Json<ApiResponse<()>>)> {
    let store = state.store.lock().await;

    match store.latest_price(&symbol.to_uppercase()) {
        Some(price) => Ok(Json(ApiResponse::ok(PriceResponse {
            symbol: symbol.to_uppercase(),
            price,
        }))),
        None => Err((
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<()>::err(format!(
                "No price found for {}",
                symbol
            ))),
        )),
    }
}

/// GET /risk/report
pub async fn get_risk_report(
    State(state): State<AppState>,
) -> Json<ApiResponse<RiskReportResponse>> {
    let store = state.store.lock().await;
    let port = state.portfolio.lock().await;

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;

    let report = state.engine.assess(&port, &store, now);

    let concentration = report
        .concentration
        .as_ref()
        .map(|c| {
            c.by_asset_class
                .iter()
                .map(|r| ConcentrationResponse {
                    label: r.label.clone(),
                    notional: r.notional,
                    percentage: r.percentage,
                    limit_breached: r.limit_breached,
                })
                .collect()
        })
        .unwrap_or_default();

    let has_breaches = report
        .concentration
        .as_ref()
        .map(|c| c.has_breaches)
        .unwrap_or(false);

    Json(ApiResponse::ok(RiskReportResponse {
        total_value: report.total_value,
        unrealised_pnl: report.unrealised_pnl,
        portfolio_var: report.portfolio_var,
        risk_score: format!("{:?}", report.risk_score),
        concentration,
        has_breaches,
    }))
}
