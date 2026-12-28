use async_trait::async_trait;

use crate::application::command::product::ImportProductCommand;
use crate::domain::exception::DomainError;

/// Versione reattiva di `ImportProductUseCase`: la future si completa quando il prodotto e' salvato (o scartato
/// perche' lo SKU esiste) e l'evento pubblicato.
#[async_trait]
pub trait ReactiveImportProductUseCase: Send + Sync {
    async fn handle(&self, command: ImportProductCommand) -> Result<(), DomainError>;
}
