# 004-supplier-bloccante: specifica

[Design](design.md) · [Task](tasks.md) · [Specifica generale](../../spec.md)

## Scopo

Gestione dei fornitori su MongoDB con lo stack bloccante.

Riferimento: `SupplierApplicationService`, `adapter/out/persistence/mongo`, `SupplierResource`. Test: sezione *Change 004* di [TEST-MATRIX.md](../../TEST-MATRIX.md).

## Requisiti

### REQ-004-01: CRUD

`/api/v1/suppliers` DEVE offrire ricerca paginata, dettaglio, POST, PUT, PATCH e DELETE.

#### Scenario: creazione

- **QUANDO** si invia un POST valido
- **ALLORA** la risposta è 201 con header `Location`

#### Scenario: modifica parziale

- **QUANDO** un PATCH contiene solo alcuni campi
- **ALLORA** cambiano solo i campi presenti e non null

#### Scenario: eliminazione

- **QUANDO** si elimina un elemento esistente
- **ALLORA** la risposta è 204; una seconda DELETE dà 404 `SUPPLIER_NOT_FOUND`

### REQ-004-02: Validazione

I vincoli DEVONO essere quelli delle request originali: al massimo 20 categorie, ognuna non vuota e di al massimo 100 caratteri.

#### Scenario: categoria vuota

- **QUANDO** una categoria è vuota
- **ALLORA** la risposta è 400

### REQ-004-03: Normalizzazione

I testi DEVONO essere salvati senza spazi esterni; `email` e categorie minuscole, `country` maiuscolo, categorie senza duplicati nell'ordine d'arrivo.

#### Scenario: PATCH delle categorie

- **QUANDO** `categories` è presente
- **ALLORA** sostituisce l'intero elenco

### REQ-004-04: Ricerca

Filtri in AND: `name` contenuto senza distinguere maiuscole, `country`, `category` come elemento dell'array, `active`.

#### Scenario: caratteri speciali

- **QUANDO** `name` contiene `.*`
- **ALLORA** è trattato come testo, non come regex

### REQ-004-05: Ordinamento

Whitelist `name`, `code`, `createdAt`, altrimenti `_id`; `_id` è il secondo criterio.

#### Scenario: valori uguali

- **QUANDO** due fornitori hanno lo stesso nome
- **ALLORA** l'ordine è stabile, per `_id`

### REQ-004-06: Identificativi

L'ObjectId DEVE essere esposto come stringa.

#### Scenario: id malformato

- **QUANDO** si chiede un id che non è un ObjectId
- **ALLORA** la risposta è 404, senza interrogare il database

### REQ-004-07: Codice unico

Due fornitori NON DEVONO avere lo stesso codice; lo garantisce anche l'indice `uk_supplier_code`.

#### Scenario: corsa

- **QUANDO** due creazioni concorrenti usano lo stesso codice
- **ALLORA** una riceve 409 `DUPLICATE_SUPPLIER_CODE`

### REQ-004-08: Documento

Collection `supplier` del database `catalog`, date BSON native, indici `idx_supplier_country` e `idx_supplier_categories`.

#### Scenario: secondo avvio

- **QUANDO** gli indici esistono già
- **ALLORA** l'avvio riesce
