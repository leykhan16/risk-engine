use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use risk_core::asset::Asset;
use crate::side::Side;
use crate::error::PortfolioError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PositionStatus {
    Open,
    Closed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub id:            Uuid,
    pub asset:         Asset,
    pub side:          Side,
    pub quantity:      Decimal,
    pub entry_price:   Decimal,
    pub current_price: Decimal,
    pub exit_price:    Option<Decimal>,
    pub opened_at:     i64,
    pub closed_at:     Option<i64>,
    pub status:        PositionStatus,
}

impl Position {
    pub fn open(
        asset:       Asset,
        side:        Side,
        quantity:    Decimal,
        entry_price: Decimal,
        opened_at:   i64,
    ) -> Result<Self, PortfolioError> {
        if quantity <= Decimal::ZERO {
            return Err(PortfolioError::InvalidQuantity(quantity));
        }
        if entry_price <= Decimal::ZERO {
            return Err(PortfolioError::InvalidPrice(entry_price));
        }
        Ok(Self {
            id:            Uuid::new_v4(),
            asset,
            side,
            quantity,
            entry_price,
            current_price: entry_price,
            exit_price:    None,
            opened_at,
            closed_at:     None,
            status:        PositionStatus::Open,
        })
    }

    pub fn update_price(&mut self, price: Decimal) -> Result<(), PortfolioError> {
        if self.status == PositionStatus::Closed {
            return Err(PortfolioError::PositionAlreadyClosed(self.id));
        }
        if price <= Decimal::ZERO {
            return Err(PortfolioError::InvalidPrice(price));
        }
        self.current_price = price;
        Ok(())
    }

    pub fn close(&mut self, exit_price: Decimal, closed_at: i64) -> Result<(), PortfolioError> {
        if self.status == PositionStatus::Closed {
            return Err(PortfolioError::PositionAlreadyClosed(self.id));
        }
        if exit_price <= Decimal::ZERO {
            return Err(PortfolioError::InvalidPrice(exit_price));
        }
        self.exit_price    = Some(exit_price);
        self.current_price = exit_price;
        self.closed_at     = Some(closed_at);
        self.status        = PositionStatus::Closed;
        Ok(())
    }

    pub fn unrealised_pnl(&self) -> Decimal {
        (self.current_price - self.entry_price)
            * self.side.pnl_multiplier()
            * self.quantity
    }

    pub fn realised_pnl(&self) -> Option<Decimal> {
        self.exit_price.map(|exit| {
            (exit - self.entry_price) * self.side.pnl_multiplier() * self.quantity
        })
    }

    pub fn pnl_percent(&self) -> Decimal {
        let entry_value = self.entry_price * self.quantity;
        if entry_value == Decimal::ZERO { return Decimal::ZERO; }
        (self.unrealised_pnl() / entry_value) * Decimal::from(100)
    }

    pub fn market_value(&self) -> Decimal { self.current_price * self.quantity }
    pub fn notional_value(&self) -> Decimal { self.entry_price * self.quantity }
    pub fn is_open(&self) -> bool { self.status == PositionStatus::Open }
    pub fn is_long(&self) -> bool { self.side == Side::Long }
    pub fn is_short(&self) -> bool { self.side == Side::Short }
}
