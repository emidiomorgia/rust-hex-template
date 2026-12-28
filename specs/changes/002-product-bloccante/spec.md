# 002-product-bloccante: specifica

[Design](design.md) · [Task](tasks.md) · [Specifica generale](../../spec.md)

## Scopo

Gestione dei prodotti su PostgreSQL con lo stack bloccante.

Riferimento: `ProductApplicationService`, `adapter/out/persistence/jpa/Product*`, `ProductResource` e mapper. Test: sezione *Change 002* di [TEST-MATRIX.md](../../TEST-MATRIX.md).

## Requisiti

### REQ-002-01: CRUD

`/api/v1/products` DEVE offrire ricerca paginata, dettaglio, POST, PUT, PATCH e DELETE.

#### Scenario: creazione

- **QUANDO** si invia un POST valido
- **ALLORA** la risposta è 201 con header `Location`

#### Scenario: modifica parziale

- **QUANDO** un PATCH contiene solo alcuni campi
- **ALLORA** cambiano solo i campi presenti e non null

#### Scenario: eliminazione

- **QUANDO** si elimina un elemento esistente
- **ALLORA** la risposta è 204; una seconda DELETE dà 404 `PRODUCT_NOT_FOUND`

### REQ-002-02: Validazione

I vincoli DEVONO essere quelli delle request originali. PATCH valida solo i campi valorizzati.

#### Scenario: id non positivo

- **QUANDO** si chiede il prodotto 0
- **ALLORA** la risposta è 400

### REQ-002-03: Ricerca

I filtri DEVONO combinarsi in AND: `name` contenuto e `category` uguale, senza distinguere maiuscole; prezzo minimo e massimo inclusi; `active`.

#### Scenario: caratteri jolly

- **QUANDO** `name` contiene `%` o `_`
- **ALLORA** restano caratteri jolly, come nell'originale

### REQ-002-04: Ordinamento

DEVE usare una whitelist (`name`, `price`, `sku`, `createdAt`), con `id` come secondo criterio.

#### Scenario: campo ignoto

- **QUANDO** il repository riceve un campo fuori whitelist
- **ALLORA** ordina per `id`

### REQ-002-05: SKU unico

Due prodotti NON DEVONO avere lo stesso SKU.

#### Scenario: duplicato

- **QUANDO** si crea un prodotto con uno SKU esistente
- **ALLORA** la risposta è 409 `DUPLICATE_SKU`

#### Scenario: SKU invariato

- **QUANDO** PUT o PATCH non cambiano lo SKU
- **ALLORA** il controllo viene saltato

### REQ-002-06: Evento di creazione

Ogni creazione riuscita DEVE chiamare `ProductEventPublisher`.

#### Scenario: transazione fallita

- **QUANDO** il commit non avviene
- **ALLORA** nessun evento viene inviato

### REQ-002-07: Prezzi

I prezzi DEVONO essere numeri JSON; la risposta a una scrittura riporta il valore ricevuto.

#### Scenario: lettura

- **QUANDO** si rilegge un prodotto salvato
- **ALLORA** il prezzo ha scala 2
