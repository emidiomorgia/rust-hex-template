use bigdecimal::{BigDecimal, One, RoundingMode, ToPrimitive, Zero};
use uuid::Uuid;

use super::{StockItemRepository, StockReservationRepository};
use crate::domain::exception::DomainError;

/// Domain service: un cliente non puo' prenotare piu' di una quota della giacenza fisica di uno SKU.
///
/// La regola non sta in un aggregato perche' servono dati che nessuna istanza in memoria possiede: la
/// giacenza (`StockItem`) e la somma delle altre prenotazioni dello stesso cliente.
///
/// L'ordine delle letture conta: prima lo `StockItem`, poi la somma. Se nel frattempo un'altra transazione
/// conferma una prenotazione, la versione dello `StockItem` letta qui e' superata e il salvataggio fallisce.
pub struct ReservationPolicy<'a> {
    stock_items: &'a dyn StockItemRepository,
    reservations: &'a dyn StockReservationRepository,
    max_customer_share: BigDecimal,
}

impl<'a> ReservationPolicy<'a> {
    pub fn new(
        stock_items: &'a dyn StockItemRepository,
        reservations: &'a dyn StockReservationRepository,
        max_customer_share: BigDecimal,
    ) -> Result<Self, DomainError> {
        if max_customer_share <= BigDecimal::zero() || max_customer_share > BigDecimal::one() {
            return Err(DomainError::InvalidArgument(
                "maxCustomerShare must be in (0, 1]".into(),
            ));
        }
        Ok(Self {
            stock_items,
            reservations,
            max_customer_share,
        })
    }

    /// `quantity` e' la quantita' totale richiesta per la prenotazione, non l'incremento.
    pub fn ensure_can_reserve(
        &self,
        reservation_id: Uuid,
        sku: &str,
        customer_code: &str,
        quantity: i32,
    ) -> Result<(), DomainError> {
        let stock_item = self
            .stock_items
            .find_by_sku(sku)?
            .ok_or_else(|| DomainError::StockItemNotFound(sku.to_owned()))?;
        let already_reserved =
            self.reservations
                .sum_reserved_quantity(sku, customer_code, reservation_id)?;
        let limit = (&self.max_customer_share * BigDecimal::from(stock_item.on_hand()))
            .with_scale_round(0, RoundingMode::Floor)
            .to_i64()
            .ok_or_else(|| DomainError::IllegalState("Limit out of range".into()))?;
        if already_reserved + i64::from(quantity) > limit {
            return Err(DomainError::CustomerShareExceeded {
                customer_code: customer_code.to_owned(),
                sku: sku.to_owned(),
                already_reserved,
                requested: quantity,
                limit,
            });
        }
        Ok(())
    }
}
