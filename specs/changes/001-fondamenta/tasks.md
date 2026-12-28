# 001-fondamenta: task

[Specifica](spec.md) · [Design](design.md) · [Tutti i task](../../tasks.md)

## 1. Progetto

- [x] 1.1 `Cargo.toml`, `rust-toolchain.toml`, `.gitignore`, `Cargo.lock`
- [x] 1.2 Matrice dei test generata dai sorgenti originali
- [x] 1.3 Dipendenze native compilate
- [x] 1.4 Migrazioni con `down.sql`
- [x] 1.5 Albero dei moduli

## 2. Contratti e adapter condivisi

- [x] 2.1 Errori, paginazione, `Clock`, `Executor`, port e unit of work
- [x] 2.2 `config/`: impostazioni, pool, wiring, OpenAPI, CORS, arresto ordinato
- [x] 2.3 REST condiviso: errori, violazioni, estrattori, `Location`, NDJSON
- [x] 2.4 Health
- [x] 2.5 `docker-compose.dev-runtime.yml`

## 3. Verifica

- [x] 3.1 `tests/common`: container condivisi e avvio su porta casuale
- [x] 3.2 `HealthAndOpenApiE2ETest` completo: Kafka con la 007, path OpenAPI con la 008

## Comandi di verifica

`cargo clippy --all-targets -- -D warnings`, `cargo test --lib`, `cargo test --test e2e health`

## Note per la ripresa

Change completata. `HealthAndOpenApiE2ETest` passa per intero.
