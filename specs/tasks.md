# Task generali

[Specifica](spec.md) · [Design](design.md) · [Roadmap con grafici](ROADMAP.md)

Stato e ordine delle change. I passi di ognuna sono nel suo `tasks.md`.

**Prossimo passo**: nessuno, migrazione completata. Una nuova modifica parte da una nuova cartella in `changes/`.

| Change | Contenuto | Dipende da | Ondata | Test | Stato |
|---|---|---|---|---|---|
| [001-fondamenta](changes/001-fondamenta/tasks.md) | crate, contratti condivisi, config, migrazioni, health, errori, OpenAPI | — | 1 | 6 | completata |
| [002-product-bloccante](changes/002-product-bloccante/tasks.md) | Product su PostgreSQL con Diesel | 001 | 2 | 70 | completata |
| [003-product-reattivo](changes/003-product-reattivo/tasks.md) | Product con SQLx, stream NDJSON | 002 | 3 | 48 | completata |
| [004-supplier-bloccante](changes/004-supplier-bloccante/tasks.md) | Supplier su MongoDB sync | 001 | 2 | 73 | completata |
| [005-supplier-reattivo](changes/005-supplier-reattivo/tasks.md) | Supplier async, stream dal cursore | 004 | 3 | 46 | completata |
| [006-category-insights](changes/006-category-insights/tasks.md) | multithreading, bloccante e reattivo | 003 | 4 | 42 | completata |
| [007-kafka-product](changes/007-kafka-product/tasks.md) | publisher, consumer, DLQ | 003 | 4 | 36 | completata |
| [008-ddd-cqs](changes/008-ddd-cqs/tasks.md) | aggregati, bus, handler, REST, integration event | 007 | 5 | 40 | completata |
| [009-frontend](changes/009-frontend/tasks.md) | copia e adattamento di path e testi | 001 | 2 | 25 | completata |
| [010-container-e-docs](changes/010-container-e-docs/tasks.md) | Dockerfile, compose, README, revisione finale | tutte | 6 | — | completata |

Le change della stessa ondata procedono in parallelo.

## Assegnazioni in corso

| Change | Modello | File assegnati |
|---|---|---|
| — | — | nessuna |

Istruzioni comuni: [AGENTS.md](AGENTS.md).

## Blocchi

Nessuno. Docker funziona tramite Docker Desktop.

## Riprendere il lavoro

1. Leggi la tabella qui sopra: stato di ogni change e prossimo passo.
2. Apri la cartella della change `in corso`: `spec.md` (cosa), `design.md` (come e perché), `tasks.md` (passi).
3. Riparti dalla prima checkbox aperta e leggi le *Note per la ripresa*.
4. Controlla lo stato reale con `git status` e i comandi di verifica: se documenti e codice non coincidono, prima si allineano i documenti.

## Regole dei documenti

- I documenti si scrivono **prima** del codice e restano sempre su disco.
- Una checkbox si chiude appena il passo è finito e verificato. Un passo lasciato a metà si descrive nelle *Note per la ripresa*.
- Un requisito nuovo va in `spec.md`; una scelta locale in `design.md`; una scelta che vale per più change in un nuovo [ADR](adr/README.md).
- Dopo ogni checkbox o test si esegue `python3 specs/update_roadmap.py`, che rigenera [ROADMAP.md](ROADMAP.md). La matrice si aggiorna con `sync_tests.py`.
- Stati: `da fare`, `in corso`, `bloccata`, `completata`. È `completata` solo se il codice compila senza warning, i test in matrice passano e i documenti sono aggiornati.

## Agenti

| Modello | Compiti |
|---|---|
| Opus | orchestrazione, ADR, contratti condivisi, bus e transazioni, Kafka, concorrenza, verifica |
| Sonnet | adapter di persistenza, service, REST, test di integrazione ed e2e |
| Haiku | DTO, command/query, mapper e relativi test, copia del frontend |

- Ogni agente riceve cartella della change, sorgenti Java di riferimento, elenco esclusivo dei file scrivibili, test da portare e comando di verifica.
- `Cargo.toml`, `mod.rs`, `config/`, `tasks.md`, `ROADMAP.md` e `TEST-MATRIX.md` li modifica solo la sessione principale.
- Al massimo 3 agenti che compilano insieme, stessa cartella `target`, niente worktree.
- Il risultato di un agente vale solo dopo che la sessione principale ha rieseguito le verifiche.
