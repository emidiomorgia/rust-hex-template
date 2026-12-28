use std::sync::Arc;

use super::channel::{IncomingChannel, RecordHandler};
use super::error::ConsumeError;
use super::mapper::to_command;
use super::message::ProductImportedMessage;
use crate::application::port::inbound::ImportProductUseCase;

pub const PRODUCT_IMPORTED_CHANNEL: IncomingChannel = IncomingChannel {
    name: "product-imported",
    topic: "pim.product-imported.v1",
    group_id: "catalog-hex-basic",
    dead_letter_topic: "pim.product-imported.v1.dlq",
};

/// Corrispettivo della risorsa REST per i messaggi: valida, traduce in command e chiama la port di ingresso.
/// Un errore sposta il messaggio in DLQ e il consumo prosegue.
///
/// L'handler usa il driver bloccante, quindi gira sul thread dedicato del canale.
pub struct ProductImportedConsumer {
    use_case: Arc<dyn ImportProductUseCase>,
}

impl ProductImportedConsumer {
    pub fn new(use_case: Arc<dyn ImportProductUseCase>) -> Self {
        Self { use_case }
    }

    pub fn consume(&self, message: Option<ProductImportedMessage>) -> Result<(), ConsumeError> {
        match ProductImportedMessage::accept(message)? {
            Some(message) => Ok(self.use_case.handle(to_command(message)?)?),
            None => Ok(()),
        }
    }
}

impl RecordHandler for ProductImportedConsumer {
    fn handle(&self, payload: Option<&[u8]>) -> Result<(), ConsumeError> {
        self.consume(ProductImportedMessage::from_payload(payload)?)
    }
}

/// Porting di `ProductImportedConsumerUnitTest`.
#[cfg(test)]
mod tests {
    use mockall::mock;
    use uuid::Uuid;

    use super::super::message::{PRODUCT_IMPORTED, sample};
    use super::*;
    use crate::application::command::product::ImportProductCommand;
    use crate::domain::exception::DomainError;

    mock! {
        UseCase {}
        impl ImportProductUseCase for UseCase {
            fn handle(&self, command: ImportProductCommand) -> Result<(), DomainError>;
        }
    }

    /// Un mock senza attese fallisce a ogni chiamata, come `verifyNoInteractions`.
    fn untouched() -> ProductImportedConsumer {
        ProductImportedConsumer::new(Arc::new(MockUseCase::new()))
    }

    #[test]
    fn valid_message_is_mapped_and_handled() {
        let message = sample(PRODUCT_IMPORTED, "SKU-1", "9.99");
        let event_id = message.event_id;
        let mut use_case = MockUseCase::new();
        use_case
            .expect_handle()
            .withf(move |c| Some(c.source_event_id) == event_id && c.sku == "SKU-1")
            .times(1)
            .returning(|_| Ok(()));

        ProductImportedConsumer::new(Arc::new(use_case))
            .consume(Some(message))
            .unwrap();
    }

    #[test]
    fn invalid_message_is_rejected_without_calling_use_case() {
        let message = sample(PRODUCT_IMPORTED, "SKU NON VALIDO", "-1");

        match untouched().consume(Some(message)) {
            Err(ConsumeError::Invalid { violations, .. }) => assert_eq!(violations.len(), 2),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn missing_data_is_rejected() {
        let mut message = sample(PRODUCT_IMPORTED, "SKU-1", "1");
        message.event_id = Some(Uuid::new_v4());
        message.data = None;

        let result = untouched().consume(Some(message));
        assert!(matches!(result, Err(ConsumeError::Invalid { .. })));
    }

    #[test]
    fn null_payload_from_failed_deserialization_is_rejected() {
        let result = untouched().consume(None);
        assert!(matches!(result, Err(ConsumeError::Unreadable(None))));
    }

    #[test]
    fn unknown_event_type_is_ignored() {
        untouched()
            .consume(Some(sample("ProductDiscontinued", "SKU-1", "1")))
            .unwrap();
    }

    #[test]
    fn unreadable_payloads_are_rejected() {
        for payload in [None, Some("null"), Some(""), Some("{ non e' json")] {
            let result = untouched().handle(payload.map(str::as_bytes));
            assert!(
                matches!(result, Err(ConsumeError::Unreadable(_))),
                "{payload:?}"
            );
        }
    }
}
