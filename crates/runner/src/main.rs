// crates/runner/src/main.rs

use api::router::build_router;
use api::state::AppState;
use market_data::store::MarketStore;
use portfolio::portfolio::Portfolio;
use portfolio::position::Position;
use portfolio::side::Side;
use risk::engine::RiskEngine;
use risk_core::asset::{Asset, AssetClass};
use risk_core::candle::Candle;
use risk_core::timeframe::Timeframe;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use std::sync::Arc;
use storage::candle_repo::{candle_count, insert_candle, load_candles};
use storage::db::init_db;
use storage::position_repo::{load_open_positions, save_position};
use tokio::sync::Mutex;

struct Rng {
    seed: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        Self { seed }
    }

    fn next_f64(&mut self) -> f64 {
        self.seed = self
            .seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.seed >> 33) as f64 / u32::MAX as f64
    }

    fn next_signed(&mut self) -> f64 {
        self.next_f64() * 2.0 - 1.0
    }
}

async fn mock_feed(
    symbol: &str,
    start_price: Decimal,
    volatility: f64,
    store: Arc<Mutex<MarketStore>>,
    portfolio: Arc<Mutex<Portfolio>>,
    pool: Arc<sqlx::SqlitePool>,
    mut rng: Rng,
) {
    let mut price = start_price;
    let timeframe = Timeframe::Minute1;
    let mut tick = 0i64;

    loop {
        let change_pct = rng.next_signed() * volatility;
        let change = price * Decimal::try_from(change_pct).unwrap_or(dec!(0));
        price = (price + change).max(dec!(0.01));

        let open = price * dec!(0.999);
        let high = price * dec!(1.003);
        let low = price * dec!(0.997);
        let volume = dec!(1000) + Decimal::from(tick % 500);
        let timestamp_ms = tick * 60_000;

        match Candle::new(
            symbol,
            timeframe,
            open,
            high,
            low,
            price,
            volume,
            timestamp_ms,
        ) {
            Ok(candle) => {
                // Persist to database
                if let Err(e) = insert_candle(&pool, &candle).await {
                    eprintln!("DB insert error: {}", e);
                }

                // Update market store
                let mut s = store.lock().await;
                if let Err(e) = s.ingest_candle(candle) {
                    eprintln!("Ingest error: {}", e);
                }
                drop(s);

                // Update portfolio prices
                let mut port = portfolio.lock().await;
                let _ = port.update_prices(symbol, price);
                drop(port);

                println!(
                    "Tick  {:>8}  price={:<14}  {}",
                    symbol,
                    price.round_dp(2),
                    if change_pct >= 0.0 { "▲" } else { "▼" }
                );
            }
            Err(e) => eprintln!("Candle error {}: {}", symbol, e),
        }

        tick += 1;
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
    }
}

#[tokio::main]
async fn main() {
    println!("=== Risk Engine v0.6 ===\n");

    // --- Initialise database ---
    let pool = init_db("sqlite:risk_engine.db")
        .await
        .expect("Failed to initialise database");
    let pool = Arc::new(pool);

    // --- Shared state ---
    let store = Arc::new(Mutex::new(MarketStore::new()));
    let portfolio = Arc::new(Mutex::new(Portfolio::new()));

    // --- Load historical candles into MarketStore ---
    println!("Loading historical data...");
    for symbol in ["BTCUSD", "ETHUSD", "EURUSD", "AAPL"] {
        let candles = load_candles(&pool, symbol, Timeframe::Minute1, 500)
            .await
            .unwrap_or_default();

        let count = candles.len();
        let mut s = store.lock().await;
        for candle in candles {
            let _ = s.ingest_candle(candle);
        }
        drop(s);

        if count > 0 {
            println!("  Loaded {} candles for {}", count, symbol);
        }
    }

    // --- Load or seed portfolio ---
    let saved_positions = load_open_positions(&pool).await.unwrap_or_default();

    {
        let mut port = portfolio.lock().await;

        if saved_positions.is_empty() {
            println!("No saved positions — seeding fresh portfolio...");

            let positions = vec![
                Position::open(
                    Asset::new("BTCUSD", AssetClass::Crypto, "USD"),
                    Side::Long,
                    dec!(0.5),
                    dec!(67000),
                    0,
                )
                .unwrap(),
                Position::open(
                    Asset::new("ETHUSD", AssetClass::Crypto, "USD"),
                    Side::Long,
                    dec!(5.0),
                    dec!(3500),
                    0,
                )
                .unwrap(),
                Position::open(
                    Asset::new("EURUSD", AssetClass::Forex, "USD"),
                    Side::Long,
                    dec!(10000.0),
                    dec!(1.08),
                    0,
                )
                .unwrap(),
                Position::open(
                    Asset::new("AAPL", AssetClass::Equity, "USD"),
                    Side::Long,
                    dec!(20.0),
                    dec!(189),
                    0,
                )
                .unwrap(),
            ];

            for pos in positions {
                if let Err(e) = save_position(&pool, &pos).await {
                    eprintln!("Failed to save position: {}", e);
                }
                port.add_position(pos);
            }
        } else {
            println!("Restored {} positions from database", saved_positions.len());
            for pos in saved_positions {
                port.add_position(pos);
            }
        }
    }

    // --- Check VaR readiness ---
    for symbol in ["BTCUSD", "ETHUSD", "EURUSD", "AAPL"] {
        let count = candle_count(&pool, symbol, Timeframe::Minute1)
            .await
            .unwrap_or(0);
        println!(
            "  {} history: {} candles {}",
            symbol,
            count,
            if count >= 252 {
                "✅ VaR ready"
            } else {
                "⏳ accumulating (need 252)"
            }
        );
    }
    println!();

    // --- Spawn mock feeds ---
    let instruments = vec![
        ("BTCUSD", dec!(67000), 0.003, 42u64),
        ("ETHUSD", dec!(3500), 0.003, 77u64),
        ("EURUSD", dec!(1.08), 0.001, 13u64),
        ("AAPL", dec!(189), 0.002, 99u64),
    ];

    for (symbol, start_price, volatility, seed) in instruments {
        let store_c = Arc::clone(&store);
        let port_c = Arc::clone(&portfolio);
        let pool_c = Arc::clone(&pool);
        let sym = symbol.to_string();

        tokio::spawn(async move {
            mock_feed(
                &sym,
                start_price,
                volatility,
                store_c,
                port_c,
                pool_c,
                Rng::new(seed),
            )
            .await;
        });
    }

    // --- Risk assessment loop ---
    let store_risk = Arc::clone(&store);
    let port_risk = Arc::clone(&portfolio);

    tokio::spawn(async move {
        let engine = RiskEngine::new();
        tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;

        loop {
            let store_lock = store_risk.lock().await;
            let port_lock = port_risk.lock().await;
            let report = engine.assess(&port_lock, &store_lock, 0);
            drop(store_lock);
            drop(port_lock);

            println!("\n╔══════════════════════════════════════╗");
            println!("║           RISK REPORT                ║");
            println!("╠══════════════════════════════════════╣");
            println!(
                "║  Total value:    {:>18}  ║",
                report.total_value.round_dp(2)
            );
            println!(
                "║  Unrealised PnL: {:>18}  ║",
                report.unrealised_pnl.round_dp(2)
            );
            println!(
                "║  Portfolio VaR:  {:>18}  ║",
                report.portfolio_var.round_dp(4)
            );
            println!(
                "║  Risk Score:     {:>18}  ║",
                format!("{:?}", report.risk_score)
            );
            println!("╠══════════════════════════════════════╣");

            if let Some(ref conc) = report.concentration {
                for r in &conc.by_asset_class {
                    println!(
                        "║  {:>10}: {:>6.1}%  {:<14}  ║",
                        r.label,
                        r.percentage,
                        if r.limit_breached { "⚠ BREACH" } else { "OK" }
                    );
                }
            }
            println!("╚══════════════════════════════════════╝\n");

            tokio::time::sleep(tokio::time::Duration::from_secs(10)).await;
        }
    });

    // --- Start API server ---
    let api_state = AppState::new(
        Arc::clone(&portfolio),
        Arc::clone(&store),
        Arc::clone(&pool),
    );

    let app = build_router(api_state);

    println!("API server starting on http://0.0.0.0:3000");

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Failed to bind port 3000");

    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("API server failed");
    });
    // Keep main alive
    loop {
        tokio::time::sleep(tokio::time::Duration::from_secs(60)).await;
    }
}
