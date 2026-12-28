# 001-fondamenta: specifica

[Design](design.md) · [Task](tasks.md) · [Specifica generale](../../spec.md)

## Scopo

Struttura del backend e contratti comuni a tutte le change: configurazione, schema, errori, health, OpenAPI.

Riferimento: package `config`, `adapter/in/rest/exception`, `application/pagination`, `src/main/resources`. Test: sezione *Change 001* di [TEST-MATRIX.md](../../TEST-MATRIX.md).

## Requisiti

### REQ-001-01: Avvio e arresto

All'avvio il servizio DEVE leggere la configurazione, eseguire le migrazioni, creare gli indici MongoDB, avviare i consumer e servire HTTP sulla porta 8080. DEVE arrestarsi in modo ordinato.

#### Scenario: arresto

- **QUANDO** arriva SIGTERM o Ctrl+C
- **ALLORA** le richieste in corso si completano prima dell'uscita

### REQ-001-02: Schema

Lo schema PostgreSQL DEVE essere creato con lo stesso SQL delle migrazioni V1 e V2 di Flyway.

#### Scenario: secondo avvio

- **QUANDO** il servizio riparte su un database già migrato
- **ALLORA** nessuna migrazione viene ripetuta

### REQ-001-03: Errori applicativi

Gli errori DEVONO avere corpo `{status, code, message, path, timestamp}` con questi status:

| Status | Codici |
|---|---|
| 400 | `INVALID_ARGUMENT` |
| 404 | `PRODUCT_NOT_FOUND`, `SUPPLIER_NOT_FOUND`, prenotazione e stock item inesistenti |
| 409 | `DUPLICATE_SKU`, `DUPLICATE_SUPPLIER_CODE`, stock item duplicato, `CONCURRENT_UPDATE` |
| 422 | violazioni delle regole di dominio |
| 503 | `INSIGHTS_TIMEOUT` |

#### Scenario: guasto interno

- **QUANDO** lo store restituisce un errore imprevisto
- **ALLORA** la risposta è 500 senza dettagli interni e il dettaglio va nel log

### REQ-001-04: Errori di validazione

Una request non valida DEVE dare 400 con `{title: "Constraint Violation", status, violations: [{field, message}]}`, elencando tutte le violazioni insieme.

#### Scenario: campo non valido

- **QUANDO** un POST ha lo SKU vuoto
- **ALLORA** `field` vale `create.request.sku`

#### Scenario: corpo assente

- **QUANDO** il corpo manca o è `null`
- **ALLORA** la violazione è su `create.request`, messaggio `must not be null`

### REQ-001-05: Conversioni fallite

I parametri non convertibili DEVONO dare 404, come in JAX-RS; un JSON malformato DEVE dare 400.

#### Scenario: id non numerico

- **QUANDO** si chiede `/api/v1/products/abc`
- **ALLORA** la risposta è 404

### REQ-001-06: Health

DEVONO esistere `/health`, `/health/live`, `/health/ready`, `/health/started`, con corpo `{status, checks: [{name, status, data?}]}`. Check: `catalog-service` (live, dato `architecture=hexagonal`), `catalog-service-started` e, in readiness, `Database connections health check`, MongoDB e Kafka.

#### Scenario: dipendenza ferma

- **QUANDO** un check è DOWN
- **ALLORA** la risposta è 503

### REQ-001-07: OpenAPI

`/openapi.json` e `/swagger-ui` DEVONO descrivere tutte le API, con titolo, descrizione, contatto e tag di `CatalogApiApplication`.

#### Scenario: documento

- **QUANDO** si legge `/openapi.json`
- **ALLORA** sono presenti i path di tutte le risorse

### REQ-001-08: CORS

Le origini ammesse DEVONO essere le porte 5173, 4173 e 3000 di localhost, sovrascrivibili con `CORS_ORIGINS`; `Location` DEVE essere un header esposto.

#### Scenario: origine ammessa

- **QUANDO** il frontend su 5173 chiama le API
- **ALLORA** la risposta autorizza l'origine

### REQ-001-09: Paginazione

`PageRequest`, `PageResult` e `SortDirection` DEVONO mantenere le regole originali: `page >= 0`, `size >= 1`, pagine totali per eccesso.

#### Scenario: ultima pagina parziale

- **QUANDO** 57 elementi con `size` 20
- **ALLORA** le pagine totali sono 3
