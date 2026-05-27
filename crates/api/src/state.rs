// crates/api/src/state.rs

use market_data::store::MarketStore;
use portfolio::portfolio::Portfolio;
use risk::engine::RiskEngine;
use sqlx::SqlitePool;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Shared application state — injected into every route handler.
///
/// Arc<Mutex<T>> for shared mutable state across async handlers.
/// RiskEngine has no mutable state so it doesn't need a Mutex.
#[derive(Clone)]
pub struct AppState {
    pub portfolio: Arc<Mutex<Portfolio>>,
    pub store: Arc<Mutex<MarketStore>>,
    pub engine: Arc<RiskEngine>,
    pub pool: Arc<SqlitePool>,
}

impl AppState {
    pub fn new(
        portfolio: Arc<Mutex<Portfolio>>,
        store: Arc<Mutex<MarketStore>>,
        pool: Arc<SqlitePool>,
    ) -> Self {
        Self {
            portfolio,
            store,
            engine: Arc::new(RiskEngine::new()),
            pool,
        }
    }
}
