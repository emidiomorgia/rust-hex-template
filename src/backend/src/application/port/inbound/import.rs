use crate::application::command::product::ImportProductCommand;
use crate::domain::exception::DomainError;

/// Port di ingresso per gli integration event in arrivo da altri microservizi.
///
/// L'adapter Kafka traduce il messaggio in `ImportProductCommand` e chiama questa port: non conosce repository
/// ne' regole applicative.
pub trait ImportProductUseCase: Send + Sync {
    /// Crea il prodotto descritto dal command. Idempotente: se lo SKU esiste gia' non fa nulla, cosi' una
    /// riconsegna dello stesso messaggio non produce errori ne' duplicati.
    fn handle(&self, command: ImportProductCommand) -> Result<(), DomainError>;
}
