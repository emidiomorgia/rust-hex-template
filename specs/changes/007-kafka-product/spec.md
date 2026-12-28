# 007-kafka-product: specifica

[Design](design.md) · [Task](tasks.md) · [Specifica generale](../../spec.md)

## Scopo

Scambio di integration event sui prodotti via Kafka, nei due stack.

Riferimento: `adapter/{in,out}/messaging/kafka`, `application/handler`, `application.properties`. Test: sezione *Change 007* di [TEST-MATRIX.md](../../TEST-MATRIX.md).

## Requisiti

### REQ-007-01: Topic

DEVONO essere usati questi nomi, con offset iniziale `earliest` e chiave SKU:

| | Bloccante | Reattivo |
|---|---|---|
| Ingresso | `pim.product-imported.v1` | `pim.product-imported.reactive.v1` |
| DLQ | `pim.product-imported.v1.dlq` | `pim.product-imported.reactive.v1.dlq` |
| Uscita | `catalog.product-created.v1` | `catalog.product-created.reactive.v1` |
| Consumer group | `catalog-hex-basic` | `catalog-hex-basic-reactive` |

#### Scenario: formato

- **QUANDO** si pubblica un evento
- **ALLORA** la busta ha `eventId`, `eventType`, `occurredAt`, `data`

### REQ-007-02: Uscita dopo il commit

Il messaggio DEVE essere costruito subito e inviato solo dopo il commit. Il bloccante non attende il broker, il reattivo sì.

#### Scenario: broker irraggiungibile

- **QUANDO** l'invio fallisce
- **ALLORA** l'errore va nel log e la richiesta riesce

#### Scenario: rollback

- **QUANDO** la transazione viene annullata
- **ALLORA** nessun messaggio parte

### REQ-007-03: Importazione

Un `ProductImported` DEVE creare il prodotto con gli stessi vincoli dell'API e pubblicare `ProductCreated`.

#### Scenario: riconsegna

- **QUANDO** lo SKU esiste già
- **ALLORA** nessuna azione e nessun errore

#### Scenario: altro evento

- **QUANDO** `eventType` è diverso
- **ALLORA** il messaggio è ignorato con un log

### REQ-007-04: Dead letter queue

I messaggi non gestibili DEVONO finire in DLQ con chiave originale e header `dead-letter-*`.

#### Scenario: messaggio non valido

- **QUANDO** il JSON è malformato, viola un vincolo o l'handler fallisce
- **ALLORA** il messaggio va in DLQ e il consumo prosegue
