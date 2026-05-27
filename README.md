# Risk Engine

A real-time portfolio risk management system built in Rust.

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│                     risk-engine                         │
├──────────┬──────────┬──────────┬──────────┬─────────────┤
│risk-core │  market  │portfolio │   risk   │   storage   │
│          │  -data   │          │          │             │
│Asset     │MarketStore│Position │VaR       │SQLite       │
│Price     │PriceHistory│Portfolio│Drawdown │Candles      │
│Candle    │MarketEvent│PnL      │Concentration│Positions │
│Timeframe │          │Exposure  │RiskEngine│             │
├──────────┴──────────┴──────────┴──────────┴─────────────┤
│                       feed                              │
│              WebSocket / Mock Feed                      │
├─────────────────────────────────────────────────────────┤
│                        api                              │
│                  REST API (axum)                        │
├─────────────────────────────────────────────────────────┤
│                       runner                            │
│              Async entry point (tokio)                  │
└─────────────────────────────────────────────────────────┘
```

## Features

- **Multi-asset support** — Forex, Crypto, Equities, Bonds, Commodities, Indices
- **Real-time risk metrics** — VaR, Maximum Drawdown, Concentration Risk
- **Live price feeds** — WebSocket integration (Binance/Coinbase) with mock feed fallback
- **REST API** — Full HTTP API via axum
- **Persistence** — SQLite storage with automatic schema migration
- **Type-safe** — Exact decimal arithmetic, validated domain types, typed errors

## Risk Metrics

| Metric             | Method                | Description                           |
| ------------------ | --------------------- | ------------------------------------- |
| Value at Risk      | Historical Simulation | Worst expected loss at 95% confidence |
| Maximum Drawdown   | Peak-to-trough        | Largest portfolio decline from peak   |
| Concentration Risk | Notional exposure     | Per asset class and symbol limits     |
| Risk Score         | Traffic light         | Green / Amber / Red signal            |

## Project Structure

```
crates/
├── risk-core/      # Core domain types (Asset, Price, Candle, Timeframe)
├── market-data/    # Market data store and price history
├── portfolio/      # Position management and PnL calculation
├── risk/           # Risk metrics (VaR, Drawdown, Concentration)
├── feed/           # WebSocket price feed (Binance/Coinbase/Mock)
├── storage/        # SQLite persistence layer
├── api/            # REST API (axum)
└── runner/         # Application entry point
```

## Getting Started

### Prerequisites

- Rust 1.75+
- OpenSSL development headers (for live feed)

```bash
# Ubuntu/Debian
sudo apt install pkg-config libssl-dev
```

### Run

```bash
git clone https://github.com/leykhan16/risk-engine
cd risk-engine
cargo run -p runner
```

### API Endpoints

| Method | Endpoint                | Description                 |
| ------ | ----------------------- | --------------------------- |
| GET    | `/health`               | System health check         |
| GET    | `/portfolio`            | All positions with live PnL |
| GET    | `/portfolio/:id`        | Single position by UUID     |
| POST   | `/portfolio/close`      | Close a position            |
| GET    | `/market/price/:symbol` | Latest price for symbol     |
| GET    | `/risk/report`          | Full risk assessment        |

### Example

```bash
# Health check
curl http://localhost:3000/health

# Live risk report
curl http://localhost:3000/risk/report | python3 -m json.tool

# Close a position
curl -X POST http://localhost:3000/portfolio/close \
  -H "Content-Type: application/json" \
  -d '{"position_id": "uuid-here", "exit_price": "45000.00"}'
```

## Built With

- [Rust](https://www.rust-lang.org/) — Systems programming language
- [tokio](https://tokio.rs/) — Async runtime
- [axum](https://github.com/tokio-rs/axum) — Web framework
- [sqlx](https://github.com/launchbadge/sqlx) — Async SQL
- [rust_decimal](https://github.com/paupino/rust-decimal) — Exact decimal arithmetic
- [serde](https://serde.rs/) — Serialization

## License

MIT
