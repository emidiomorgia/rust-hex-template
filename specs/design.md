# Design generale

[Specifica](spec.md) · [Task](tasks.md) · [ADR](adr/README.md)

Scelte tecniche comuni a tutte le change. Le decisioni trasversali sono negli [ADR](adr/README.md); quelle locali nel `design.md` di ogni change.

## Architettura

```
adapter/inbound  ──►  port/inbound  ──►  service, handler  ──►  port/outbound  ◄──  adapter/outbound
(REST, Kafka)         (casi d'uso)       (application)          (contratti)         (PostgreSQL, MongoDB, Kafka, bus)
```

Le dipendenze puntano verso l'interno: `domain` non importa nulla, `application` importa solo `domain`, gli adapter importano `application`. `config` è l'unico punto che conosce tutti.

## Struttura

```
src/backend/src
├── domain/{model, exception, shared, reservation}
├── application/{port/{inbound,outbound}[/reactive], command, query, dto, mapper, pagination,
│                service[/reactive], handler[/reactive], simulation, exception, cqs, reservation}
├── adapter/inbound/{rest[/reactive,/reservation], health, messaging/kafka[/reactive]}
├── adapter/outbound/{persistence/{postgres/{diesel,sqlx},mongo[/reactive]}, messaging/kafka, bus/memory}
└── config
src/backend/tests/{database, e2e, common}/
src/frontend
```

`in` è una parola riservata in Rust, quindi i package `in`/`out` diventano `inbound`/`outbound`.

## Corrispondenze

| Quarkus | Rust |
|---|---|
| Quarkus REST, event loop | `axum` su `tokio` |
| Worker thread, `@Blocking` | `spawn_blocking` nell'adapter REST; port e service sincroni |
| `Uni` / `Multi` | `async fn` (`async-trait` sulle port) / `BoxStream` |
| Hibernate ORM Panache | `diesel` + `r2d2` |
| Hibernate Reactive | `sqlx` |
| MongoDB Panache | `mongodb` (API `sync` e async) |
| Flyway | `diesel_migrations`, eseguite all'avvio |
| SmallRye Kafka | `rdkafka` |
| CDI | constructor injection manuale in `config/` |
| JTA | unit of work: `begin` → `commit`, rollback nel `Drop` |
| Eventi CDI asincroni | bus su misura |
| Bean Validation | builder interno, con gli stessi messaggi |
| MapStruct, Lombok | `From` e funzioni di mapping |
| SmallRye OpenAPI / Health | `utoipa` / modulo scritto a mano |
| `BigDecimal`, `Instant` | `bigdecimal`, `chrono::DateTime<Utc>` |
| Dev Services | compose in sviluppo, `testcontainers` nei test |

## Comandi di verifica

Da `src/backend`:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --lib                 # unit test, senza Docker
cargo test --test database    # richiede Docker, come i seguenti
cargo test --test e2e
```

Da `src/frontend`: `npm ci`, poi `npm test`, `npm run lint`, `npm run build`.
