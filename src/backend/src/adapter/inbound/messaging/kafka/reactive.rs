//! Versione reattiva di `product_imported`: topic, gruppo e DLQ propri.

use std::sync::Arc;

use async_trait::async_trait;

use super::channel::{IncomingChannel, ReactiveRecordHandler};
use super::error::ConsumeError;
use super::mapper::to_command;
use super::message::ProductImportedMessage;
use crate::application::port::inbound::reactive::ReactiveImportProductUseCase;

pub const PRODUCT_IMPORTED_REACTIVE_CHANNEL: IncomingChannel = IncomingChannel {
    name: "product-imported-reactive",
    topic: "pim.product-imported.reactive.v1",
    group_id: "catalog-hex-basic-reactive",
    dead_letter_topic: "pim.product-imported.reactive.v1.dlq",
};

/// Tutto il lavoro a valle e' non bloccante, quindi gira in un task del runtime.
pub struct ReactiveProductImportedConsumer {
    use_case: Arc<dyn ReactiveImportProductUseCase>,
}

impl ReactiveProductImportedConsumer {
    pub fn new(use_case: Arc<dyn ReactiveImportProductUseCase>) -> Self {
        Self { use_case }
    }

    pub async fn consume(
        &self,
        message: Option<ProductImportedMessage>,
    ) -> Result<(), ConsumeError> {
        match ProductImportedMessage::accept(message)? {
            Some(message) => Ok(self.use_case.handle(to_command(message)?).await?),
            None => Ok(()),
        }
    }
}

#[async_trait]
impl ReactiveRecordHandler for ReactiveProductImportedConsumer {
    async fn handle(&self, payload: Option<&[u8]>) -> Result<(), ConsumeError> {
        self.consume(ProductImportedMessage::from_payload(payload)?)
            .await
    }
}

/// Porting di `ReactiveProductImportedConsumerUnitTest`.
#[cfg(test)]
mod tests {
    use mockall::mock;

    use super::super::message::{PRODUCT_IMPORTED, sample};
    use super::*;
    use crate::application::command::product::ImportProductCommand;
    use crate::domain::exception::DomainError;

    mock! {
        UseCase {}
        #[async_trait]
        impl ReactiveImportProductUseCase for UseCase {
            async fn handle(&self, command: ImportProductCommand) -> Result<(), DomainError>;
        }
    }

    /// Un mock senza attese fallisce a ogni chiamata, come `verifyNoInteractions`.
    fn untouched() -> ReactiveProductImportedConsumer {
        ReactiveProductImportedConsumer::new(Arc::new(MockUseCase::new()))
    }

    #[tokio::test]
    async fn valid_message_is_mapped_and_handled() {
        let message = sample(PRODUCT_IMPORTED, "SKU-1", "9.99");
        let event_id = message.event_id;
        let mut use_case = MockUseCase::new();
        use_case
            .expect_handle()
            .withf(move |c| c.sku == "SKU-1" && Some(c.source_event_id) == event_id)
            .times(1)
            .returning(|_| Ok(()));

        ReactiveProductImportedConsumer::new(Arc::new(use_case))
            .consume(Some(message))
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn use_case_failure_fails_the_uni() {
        let mut use_case = MockUseCase::new();
        use_case
            .expect_handle()
            .returning(|_| Err(DomainError::IllegalState("db down".into())));

        let error = ReactiveProductImportedConsumer::new(Arc::new(use_case))
            .consume(Some(sample(PRODUCT_IMPORTED, "SKU-1", "1")))
            .await
            .unwrap_err();

        assert!(matches!(
            error,
            ConsumeError::Handler(DomainError::IllegalState(_))
        ));
        assert!(error.to_string().contains("db down"));
    }

    #[tokio::test]
    async fn invalid_message_fails_without_calling_use_case() {
        let message = sample(PRODUCT_IMPORTED, "SKU NON VALIDO", "-1");
        let result = untouched().consume(Some(message)).await;
        assert!(matches!(result, Err(ConsumeError::Invalid { .. })));
    }

    #[tokio::test]
    async fn null_payload_fails() {
        let result = untouched().consume(None).await;
        assert!(matches!(result, Err(ConsumeError::Unreadable(None))));
    }

    #[tokio::test]
    async fn unknown_event_type_completes_without_handling() {
        untouched()
            .consume(Some(sample("ProductDiscontinued", "SKU-1", "1")))
            .await
            .unwrap();
    }
}
