use thiserror::Error;
use uuid::Uuid;

pub type BoxError = Box<dyn std::error::Error + Send + Sync>;

/// Errori previsti dal dominio, con un codice stabile esposto anche dall'API.
///
/// Raccoglie le eccezioni di `domain/exception`, `domain/shared` e `domain/reservation/exception`
/// dell'originale.
#[derive(Debug, Error)]
pub enum DomainError {
    #[error("Product {0} not found")]
    ProductNotFound(i64),
    #[error("A product with SKU '{0}' already exists")]
    DuplicateSku(String),
    #[error("Supplier {0} not found")]
    SupplierNotFound(String),
    #[error("A supplier with code '{0}' already exists")]
    DuplicateSupplierCode(String),

    #[error("Reservation {0} not found")]
    ReservationNotFound(Uuid),
    #[error("Stock item '{0}' not found")]
    StockItemNotFound(String),
    #[error("A stock item with SKU '{0}' already exists")]
    DuplicateStockItem(String),
    /// L'aggregato e' stato modificato da un'altra transazione dopo la lettura: l'operazione si puo' ripetere.
    #[error("{aggregate} {id} was modified by another request, please retry")]
    ConcurrentUpdate { aggregate: &'static str, id: String },
    #[error(
        "Customer '{customer_code}' can reserve at most {limit} units of '{sku}': {already_reserved} already reserved, {requested} requested"
    )]
    CustomerShareExceeded {
        customer_code: String,
        sku: String,
        already_reserved: i64,
        requested: i32,
        limit: i64,
    },
    #[error("Only {available} units of '{sku}' are available, {requested} requested")]
    InsufficientStock {
        sku: String,
        requested: i32,
        available: i32,
    },
    #[error(
        "Stock of '{sku}' cannot be set to {on_hand}: {allocated} units are already allocated to reservations"
    )]
    StockBelowAllocated {
        sku: String,
        on_hand: i32,
        allocated: i32,
    },

    /// Equivalente di `IllegalArgumentException`.
    #[error("{0}")]
    InvalidArgument(String),
    /// Equivalente di `IllegalStateException`: errore di programmazione, non un esito previsto.
    #[error("{0}")]
    IllegalState(String),
    /// Guasto di uno store o del broker: il core lo propaga senza conoscerne la tecnologia.
    #[error("{0}")]
    Infrastructure(#[source] BoxError),
}

impl DomainError {
    pub fn infrastructure(error: impl Into<BoxError>) -> Self {
        Self::Infrastructure(error.into())
    }

    pub fn code(&self) -> &'static str {
        match self {
            Self::ProductNotFound(_) => "PRODUCT_NOT_FOUND",
            Self::DuplicateSku(_) => "DUPLICATE_SKU",
            Self::SupplierNotFound(_) => "SUPPLIER_NOT_FOUND",
            Self::DuplicateSupplierCode(_) => "DUPLICATE_SUPPLIER_CODE",
            Self::ReservationNotFound(_) => "RESERVATION_NOT_FOUND",
            Self::StockItemNotFound(_) => "STOCK_ITEM_NOT_FOUND",
            Self::DuplicateStockItem(_) => "DUPLICATE_STOCK_ITEM",
            Self::ConcurrentUpdate { .. } => "CONCURRENT_UPDATE",
            Self::CustomerShareExceeded { .. } => "CUSTOMER_SHARE_EXCEEDED",
            Self::InsufficientStock { .. } => "INSUFFICIENT_STOCK",
            Self::StockBelowAllocated { .. } => "STOCK_BELOW_ALLOCATED",
            Self::InvalidArgument(_) => "INVALID_ARGUMENT",
            Self::IllegalState(_) | Self::Infrastructure(_) => "INTERNAL_ERROR",
        }
    }
}
