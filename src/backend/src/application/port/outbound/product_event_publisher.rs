use crate::application::port::outbound::TransactionSynchronizations;
use crate::domain::model::Product;

/// Port di uscita per gli integration event sui prodotti.
///
/// Con una transazione attiva l'evento parte solo dopo il commit; senza (`None`) parte subito.
/// Un invio fallito non e' un errore per il chiamante: il prodotto e' gia' salvato.
pub trait ProductEventPublisher: Send + Sync {
    fn publish_created(
        &self,
        product: &Product,
        transaction: Option<&dyn TransactionSynchronizations>,
    );
}
