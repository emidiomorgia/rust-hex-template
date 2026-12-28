use uuid::Uuid;

use crate::application::cqs::Command;

/// Crea una prenotazione; la risposta e' il suo id.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaceReservationCommand {
    pub sku: String,
    pub customer_code: String,
    pub quantity: i32,
    pub note: Option<String>,
}

impl Command for PlaceReservationCommand {
    type Response = Uuid;
}

/// Sostituisce i campi modificabili (PUT).
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeReservationCommand {
    pub id: Uuid,
    pub quantity: i32,
    pub note: Option<String>,
}

impl Command for ChangeReservationCommand {
    type Response = ();
}

/// Aggiornamento parziale (PATCH): i campi `None` non cambiano.
#[derive(Debug, Clone, PartialEq)]
pub struct PatchReservationCommand {
    pub id: Uuid,
    pub quantity: Option<i32>,
    pub note: Option<String>,
}

impl Command for PatchReservationCommand {
    type Response = ();
}

/// Cancella una prenotazione e ne libera la quantita'.
#[derive(Debug, Clone, PartialEq)]
pub struct CancelReservationCommand {
    pub id: Uuid,
}

impl Command for CancelReservationCommand {
    type Response = ();
}

/// Registra la giacenza iniziale di uno SKU.
#[derive(Debug, Clone, PartialEq)]
pub struct RegisterStockItemCommand {
    pub sku: String,
    pub product_name: String,
    pub on_hand: i32,
}

impl Command for RegisterStockItemCommand {
    type Response = ();
}

/// Rettifica la giacenza fisica.
#[derive(Debug, Clone, PartialEq)]
pub struct AdjustStockCommand {
    pub sku: String,
    pub on_hand: i32,
}

impl Command for AdjustStockCommand {
    type Response = ();
}
