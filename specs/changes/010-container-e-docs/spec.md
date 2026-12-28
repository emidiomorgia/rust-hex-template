# 010-container-e-docs: specifica

[Design](design.md) · [Task](tasks.md) · [Specifica generale](../../spec.md)

## Scopo

Avvio dell'intero stack con un comando, documentazione e revisione finale.

Riferimento: `Dockerfile`, compose e README dell'originale. Test: sezione *Change 010* di [TEST-MATRIX.md](../../TEST-MATRIX.md).

## Requisiti

### REQ-010-01: Immagine del backend

Il Dockerfile DEVE essere multi-stage, con cache delle dipendenze, utente non root e porta 8080.

#### Scenario: solo codice cambiato

- **QUANDO** si ricostruisce l'immagine
- **ALLORA** le dipendenze non si ricompilano

### REQ-010-02: Compose

DEVE includere le dipendenze, il backend (8080) e il frontend (3000), con le attese sugli health check.

#### Scenario: avvio

- **QUANDO** si esegue `docker compose up -d --build`
- **ALLORA** il backend parte quando le dipendenze sono sane, e il frontend dopo il backend

### REQ-010-03: Documentazione

README della root e del backend in italiano, con la struttura degli originali e le differenze Rust.

#### Scenario: nuovo sviluppatore

- **QUANDO** segue il README
- **ALLORA** avvia il progetto e i test

### REQ-010-04: Matrice completa

Ogni riga della matrice DEVE essere in stato `passa`.

#### Scenario: controllo

- **QUANDO** si esegue la suite
- **ALLORA** nessun test originale è scoperto

### REQ-010-05: Prova dello stack

CRUD, stream, insight e prenotazioni DEVONO funzionare dal browser.

#### Scenario: messaggi

- **QUANDO** si crea una prenotazione
- **ALLORA** l'evento è visibile in Redpanda Console
