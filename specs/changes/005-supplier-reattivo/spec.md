# 005-supplier-reattivo: specifica

[Design](design.md) · [Task](tasks.md) · [Specifica generale](../../spec.md)

## Scopo

Gestione dei fornitori su MongoDB con lo stack reattivo.

Riferimento: `ReactiveSupplier*`, `adapter/out/persistence/mongo/reactive`, `ReactiveSupplierResource`. Test: sezione *Change 005* di [TEST-MATRIX.md](../../TEST-MATRIX.md).

## Requisiti

### REQ-005-01: CRUD

`/api/v1/reactive/suppliers` DEVE offrire ricerca paginata, dettaglio, POST, PUT, PATCH e DELETE.

#### Scenario: creazione

- **QUANDO** si invia un POST valido
- **ALLORA** la risposta è 201 con header `Location`

#### Scenario: modifica parziale

- **QUANDO** un PATCH contiene solo alcuni campi
- **ALLORA** cambiano solo i campi presenti e non null

#### Scenario: eliminazione

- **QUANDO** si elimina un elemento esistente
- **ALLORA** la risposta è 204; una seconda DELETE dà 404 `SUPPLIER_NOT_FOUND`

### REQ-005-02: Ricerca parallela

Lista e conteggio DEVONO partire insieme.

#### Scenario: errore

- **QUANDO** una delle due operazioni fallisce
- **ALLORA** la ricerca fallisce subito con quell'errore

### REQ-005-03: Stream dal cursore

`GET .../stream` DEVE emettere NDJSON leggendo dal cursore, con backpressure.

#### Scenario: paginazione

- **QUANDO** si passano `page` e `size`
- **ALLORA** vengono ignorati

#### Scenario: client lento

- **QUANDO** il client legge piano
- **ALLORA** il cursore avanza al suo ritmo

### REQ-005-04: Dati condivisi

I due stack DEVONO vedere gli stessi dati.

#### Scenario: lettura incrociata

- **QUANDO** si crea con uno stack
- **ALLORA** l'altro trova il fornitore
