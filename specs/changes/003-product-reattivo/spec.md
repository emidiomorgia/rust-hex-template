# 003-product-reattivo: specifica

[Design](design.md) · [Task](tasks.md) · [Specifica generale](../../spec.md)

## Scopo

Gestione dei prodotti su PostgreSQL con lo stack reattivo.

Riferimento: `ReactiveProduct*`, `adapter/out/persistence/jpa/reactive`, `ReactiveProductResource`. Test: sezione *Change 003* di [TEST-MATRIX.md](../../TEST-MATRIX.md).

## Requisiti

### REQ-003-01: CRUD

`/api/v1/reactive/products` DEVE offrire ricerca paginata, dettaglio, POST, PUT, PATCH e DELETE.

#### Scenario: creazione

- **QUANDO** si invia un POST valido
- **ALLORA** la risposta è 201 con header `Location`

#### Scenario: modifica parziale

- **QUANDO** un PATCH contiene solo alcuni campi
- **ALLORA** cambiano solo i campi presenti e non null

#### Scenario: eliminazione

- **QUANDO** si elimina un elemento esistente
- **ALLORA** la risposta è 204; una seconda DELETE dà 404 `PRODUCT_NOT_FOUND`

### REQ-003-02: Stream

`GET .../stream` DEVE restituire `application/x-ndjson`, un prodotto per riga, con gli stessi filtri e ordinamento della ricerca.

#### Scenario: paginazione

- **QUANDO** si passano `page` e `size`
- **ALLORA** vengono ignorati

#### Scenario: nessun consumatore

- **QUANDO** lo stream non viene letto
- **ALLORA** nessuna query parte

### REQ-003-03: Pubblicazione dopo il commit

Ogni scrittura DEVE stare in una transazione; il publisher si chiama solo dopo il commit.

#### Scenario: creazione

- **QUANDO** si crea un prodotto
- **ALLORA** la risposta attende la conferma dell'invio

#### Scenario: client disconnesso

- **QUANDO** il client chiude la connessione durante la scrittura
- **ALLORA** commit ed evento arrivano comunque a termine

### REQ-003-04: Dati condivisi

I due stack DEVONO vedere gli stessi dati.

#### Scenario: lettura incrociata

- **QUANDO** si crea con uno stack
- **ALLORA** l'altro trova il prodotto
