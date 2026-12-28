use std::sync::Arc;

use bigdecimal::BigDecimal;
use uuid::Uuid;

use crate::application::clock::Clock;
use crate::application::cqs::CommandHandler;
use crate::application::reservation::command::{
    AdjustStockCommand, CancelReservationCommand, ChangeReservationCommand,
    PatchReservationCommand, PlaceReservationCommand, RegisterStockItemCommand,
};
use crate::application::reservation::port::ReservationUnitOfWork;
use crate::domain::exception::DomainError;
use crate::domain::reservation::{ReservationPolicy, StockItem, StockReservation};

type Transaction = dyn ReservationUnitOfWork;

/// Application service, lato command: invocato dal bus su un thread diverso dal chiamante, nella transazione
/// aperta dal bus.
///
/// Ogni command sulle prenotazioni modifica solo `StockReservation`. La giacenza cambia in reazione al domain
/// event, in `ReservationDomainEventHandler`.
pub struct ReservationCommandHandler {
    max_customer_share: BigDecimal,
    clock: Arc<dyn Clock>,
}

impl ReservationCommandHandler {
    pub fn new(max_customer_share: BigDecimal, clock: Arc<dyn Clock>) -> Self {
        Self {
            max_customer_share,
            clock,
        }
    }

    fn policy<'a>(
        &self,
        transaction: &'a Transaction,
    ) -> Result<ReservationPolicy<'a>, DomainError> {
        ReservationPolicy::new(
            transaction.stock_items(),
            transaction.reservations(),
            self.max_customer_share.clone(),
        )
    }
}

fn load(transaction: &Transaction, id: Uuid) -> Result<StockReservation, DomainError> {
    transaction
        .reservations()
        .find_by_id(id)?
        .ok_or(DomainError::ReservationNotFound(id))
}

impl CommandHandler<PlaceReservationCommand, Transaction> for ReservationCommandHandler {
    fn handle(
        &self,
        command: PlaceReservationCommand,
        transaction: &Transaction,
    ) -> Result<Uuid, DomainError> {
        let mut reservation = StockReservation::place(
            Uuid::new_v4(),
            command.sku,
            command.customer_code,
            command.quantity,
            command.note,
            &self.policy(transaction)?,
            self.clock.now(),
        )?;
        transaction.reservations().save(&mut reservation)?;
        Ok(reservation.id())
    }
}

impl CommandHandler<ChangeReservationCommand, Transaction> for ReservationCommandHandler {
    fn handle(
        &self,
        command: ChangeReservationCommand,
        transaction: &Transaction,
    ) -> Result<(), DomainError> {
        let mut reservation = load(transaction, command.id)?;
        reservation.change(
            command.quantity,
            command.note,
            &self.policy(transaction)?,
            self.clock.now(),
        )?;
        transaction.reservations().save(&mut reservation)
    }
}

impl CommandHandler<PatchReservationCommand, Transaction> for ReservationCommandHandler {
    fn handle(
        &self,
        command: PatchReservationCommand,
        transaction: &Transaction,
    ) -> Result<(), DomainError> {
        let mut reservation = load(transaction, command.id)?;
        let quantity = command.quantity.unwrap_or(reservation.quantity());
        let note = command
            .note
            .or_else(|| reservation.note().map(str::to_owned));
        reservation.change(quantity, note, &self.policy(transaction)?, self.clock.now())?;
        transaction.reservations().save(&mut reservation)
    }
}

impl CommandHandler<CancelReservationCommand, Transaction> for ReservationCommandHandler {
    fn handle(
        &self,
        command: CancelReservationCommand,
        transaction: &Transaction,
    ) -> Result<(), DomainError> {
        let mut reservation = load(transaction, command.id)?;
        reservation.cancel(self.clock.now());
        transaction.reservations().delete(&mut reservation)
    }
}

impl CommandHandler<RegisterStockItemCommand, Transaction> for ReservationCommandHandler {
    fn handle(
        &self,
        command: RegisterStockItemCommand,
        transaction: &Transaction,
    ) -> Result<(), DomainError> {
        let stock_items = transaction.stock_items();
        if stock_items.find_by_sku(&command.sku)?.is_some() {
            return Err(DomainError::DuplicateStockItem(command.sku));
        }
        let mut stock_item = StockItem::register(
            command.sku,
            command.product_name,
            command.on_hand,
            self.clock.now(),
        )?;
        stock_items.save(&mut stock_item)
    }
}

impl CommandHandler<AdjustStockCommand, Transaction> for ReservationCommandHandler {
    fn handle(
        &self,
        command: AdjustStockCommand,
        transaction: &Transaction,
    ) -> Result<(), DomainError> {
        let stock_items = transaction.stock_items();
        let mut stock_item = stock_items
            .find_by_sku(&command.sku)?
            .ok_or(DomainError::StockItemNotFound(command.sku))?;
        stock_item.adjust_on_hand(command.on_hand, self.clock.now())?;
        stock_items.save(&mut stock_item)
    }
}
