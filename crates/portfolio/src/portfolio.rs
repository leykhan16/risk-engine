use std::collections::HashMap;
use rust_decimal::Decimal;
use uuid::Uuid;
use crate::error::PortfolioError;
use crate::position::{Position, PositionStatus};

#[derive(Debug, Clone)]
pub struct PortfolioSummary {
    pub total_market_value:   Decimal,
    pub total_notional:       Decimal,
    pub total_unrealised_pnl: Decimal,
    pub total_realised_pnl:   Decimal,
    pub open_position_count:  usize,
    pub exposure_by_class:    HashMap<String, Decimal>,
}

#[derive(Debug, Default)]
pub struct Portfolio {
    positions:    HashMap<Uuid, Position>,
    realised_pnl: Decimal,
}

impl Portfolio {
    pub fn new() -> Self { Self::default() }

    pub fn add_position(&mut self, position: Position) {
        self.positions.insert(position.id, position);
    }

    pub fn update_prices(&mut self, symbol: &str, price: Decimal) -> Result<(), PortfolioError> {
        let ids: Vec<Uuid> = self.positions.values()
            .filter(|p| p.asset.symbol == symbol && p.is_open())
            .map(|p| p.id)
            .collect();
        for id in ids {
            if let Some(pos) = self.positions.get_mut(&id) {
                pos.update_price(price)?;
            }
        }
        Ok(())
    }

    pub fn close_position(
        &mut self,
        id:         Uuid,
        exit_price: Decimal,
        closed_at:  i64,
    ) -> Result<(), PortfolioError> {
        let position = self.positions.get_mut(&id)
            .ok_or(PortfolioError::PositionNotFound(id))?;
        position.close(exit_price, closed_at)?;
        if let Some(pnl) = position.realised_pnl() {
            self.realised_pnl += pnl;
        }
        Ok(())
    }

    pub fn get_position(&self, id: Uuid) -> Option<&Position> {
        self.positions.get(&id)
    }

    pub fn open_positions(&self) -> Vec<&Position> {
        self.positions.values().filter(|p| p.is_open()).collect()
    }

    pub fn closed_positions(&self) -> Vec<&Position> {
        self.positions.values().filter(|p| p.status == PositionStatus::Closed).collect()
    }

    pub fn total_unrealised_pnl(&self) -> Decimal {
        self.open_positions().iter().map(|p| p.unrealised_pnl()).sum()
    }

    pub fn total_realised_pnl(&self) -> Decimal { self.realised_pnl }

    pub fn total_market_value(&self) -> Decimal {
        self.open_positions().iter().map(|p| p.market_value()).sum()
    }

    pub fn exposure_by_asset_class(&self) -> HashMap<String, Decimal> {
        let mut exposure: HashMap<String, Decimal> = HashMap::new();
        for pos in self.open_positions() {
            let class_label = format!("{:?}", pos.asset.asset_class);
            *exposure.entry(class_label).or_insert(Decimal::ZERO) += pos.notional_value();
        }
        exposure
    }

    pub fn summary(&self) -> PortfolioSummary {
        let open = self.open_positions();
        PortfolioSummary {
            total_market_value:   open.iter().map(|p| p.market_value()).sum(),
            total_notional:       open.iter().map(|p| p.notional_value()).sum(),
            total_unrealised_pnl: self.total_unrealised_pnl(),
            total_realised_pnl:   self.total_realised_pnl(),
            open_position_count:  open.len(),
            exposure_by_class:    self.exposure_by_asset_class(),
        }
    }
}
