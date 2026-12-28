# Specifica generale: migrazione di quarkus-hex-template a Rust

[Design](design.md) · [Task](tasks.md) · [Roadmap](ROADMAP.md) · [ADR](adr/README.md) · [Matrice dei test](TEST-MATRIX.md)

Requisiti che valgono per tutte le change. Quelli di dettaglio sono nella `spec.md` di ogni change.

## Scopo

Riprodurre in Rust il progetto `quarkus-hex-template`: stessa architettura esagonale, stesse coppie bloccante/reattivo su PostgreSQL, MongoDB, multithreading e Kafka, stessa sezione DDD + CQS, stesso frontend.

## Requisiti

### REQ-000-01: Riferimento in sola lettura

Il progetto Quarkus NON DEVE essere modificato. In caso di dubbio vale il suo sorgente, non questi documenti.

### REQ-000-02: Stesso comportamento

API `/api/v1/**`, codici, messaggi, dati e topic DEVONO coincidere con l'originale. Nessuna funzione in più.

#### Scenario: differenza inevitabile

- **QUANDO** una libreria o il linguaggio impongono un comportamento diverso
- **ALLORA** la differenza è scritta nel `design.md` della change o in un ADR

### REQ-000-03: Stessi test

Ogni test originale (361 Java, 25 frontend) DEVE avere una riga nella [matrice](TEST-MATRIX.md), con stesso nome, dati e asserzioni. Nessuno si elimina, accorpa o indebolisce.

#### Scenario: test basato su mock di Panache o `Emitter`

- **QUANDO** l'oggetto simulato non esiste in Rust
- **ALLORA** il test conserva nome e intento e verifica l'equivalente; la matrice descrive l'adattamento

#### Scenario: compito del framework

- **QUANDO** si scrive codice che in Java apparteneva al framework
- **ALLORA** ha test propri, elencati a parte in fondo alla matrice

### REQ-000-04: Esempi in coppia

Ogni esempio bloccante DEVE avere la sua versione reattiva, tranne la sezione DDD + CQS, solo bloccante come nell'originale.

### REQ-000-05: Lavoro interrompibile

Documenti e stato DEVONO bastare per riprendere il lavoro in una nuova sessione.

## Vincoli decisi dall'utente

| Tema | Scelta |
|---|---|
| Stack bloccante | Diesel sync e driver MongoDB sync, su thread bloccanti |
| Stack reattivo | SQLx e driver MongoDB async |
| DDD + CQS | bus su misura, unit of work esplicita |
| Codice | crate unico, moduli che ricalcano i package Java |
| Frontend | copiato; path operativi `/health`, `/openapi.json`, `/swagger-ui` |
| Esecuzione | agenti in parallelo: modelli semplici per i compiti ripetitivi, Opus per orchestrazione e verifica |

## Fuori ambito

TLS verso PostgreSQL e Kafka, outbox transazionale, versione reattiva della sezione DDD.
