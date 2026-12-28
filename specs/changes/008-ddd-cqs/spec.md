# 008-ddd-cqs: specifica

[Design](design.md) · [Task](tasks.md) · [Specifica generale](../../spec.md)

## Scopo

Prenotazioni e giacenze con Domain-Driven Design e Command Query Separation.

Riferimento: `domain/{shared,reservation}`, `application/{cqs,reservation}`, `adapter/out/bus/cdi`, `adapter/**/reservation`. Test: sezione *Change 008* di [TEST-MATRIX.md](../../TEST-MATRIX.md).

## Requisiti

### REQ-008-01: Endpoint

Sotto `/api/v1/ddd` DEVONO esistere `reservations` (GET, GET/{id}, POST, PUT, PATCH, DELETE) e `stock-items` (GET, POST, PATCH/{sku}).

#### Scenario: creazione

- **QUANDO** si prenota della merce
- **ALLORA** la risposta è 201 e viene da una query successiva al commit

### REQ-008-02: `StockItem`

DEVE valere sempre `0 <= allocated <= onHand`.

#### Scenario: merce insufficiente

- **QUANDO** si impegna più del disponibile
- **ALLORA** l'operazione fallisce e lo stato non cambia

### REQ-008-03: `StockReservation`

`place`, `change` e `cancel` DEVONO registrare il proprio domain event.

#### Scenario: solo nota

- **QUANDO** cambia solo la nota
- **ALLORA** nessun evento

### REQ-008-04: Quota per cliente

Un cliente NON DEVE prenotare più di una quota della giacenza fisica (default 0.5, per difetto).

#### Scenario: altre prenotazioni

- **QUANDO** la somma con le altre prenotazioni supera il limite
- **ALLORA** la risposta è 422

#### Scenario: riduzione

- **QUANDO** si riduce una prenotazione oltre il limite attuale
- **ALLORA** è sempre ammessa

### REQ-008-05: CQS

Un command DEVE restituire al più un id; una query non scrive.

#### Scenario: risposta HTTP

- **QUANDO** un command riesce
- **ALLORA** il corpo viene letto con una query

### REQ-008-06: Bus

Handler su thread diversi dal chiamante, in sequenza, in una sola transazione per command e per tutti i domain event conseguenti.

#### Scenario: errore

- **QUANDO** un handler qualsiasi fallisce
- **ALLORA** tutto è annullato e il chiamante riceve l'errore originale

#### Scenario: nessun handler

- **QUANDO** si invia un command non registrato
- **ALLORA** il bus dà errore

### REQ-008-07: Concorrenza

Un aggregato modificato da altri dopo la lettura NON DEVE essere sovrascritto.

#### Scenario: modifica concorrente

- **QUANDO** la versione letta è superata
- **ALLORA** la risposta è 409 `CONCURRENT_UPDATE`

### REQ-008-08: Integration event

Su `catalog.stock-reservation.v1`, dopo il commit e con chiave uguale all'id: `StockReservationConfirmed`, `StockReservationChanged`, `StockReservationCancelled`.

#### Scenario: merce insufficiente

- **QUANDO** la transazione è annullata
- **ALLORA** nessun messaggio

### REQ-008-09: Lettura

Le view DEVONO unire le due tabelle.

#### Scenario: caratteri speciali

- **QUANDO** un filtro contiene `%`, `_` o `!`
- **ALLORA** sono testo normale
