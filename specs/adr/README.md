# Architecture Decision Record

Un ADR registra una decisione che vale per più change o che costerebbe molto cambiare. Le scelte locali stanno nel `design.md` della change.

- Numerazione progressiva; il file non si cancella. Una decisione superata prende stato `sostituita da NNNN`.
- Sezioni: Stato, Contesto, Decisione, Conseguenze, Alternative scartate.

| ADR | Decisione | Stato | Change |
|---|---|---|---|
| [0001](0001-crate-unico.md) | Crate unico a moduli | accettata, decisione dell'utente | 001 |
| [0002](0002-librerie-di-persistenza.md) | Diesel e MongoDB sync, SQLx e MongoDB async | accettata, decisione dell'utente | 002, 003, 004, 005 |
| [0003](0003-unit-of-work-esplicita.md) | Unit of work al posto di `@Transactional` | accettata | 001, 002, 003, 008 |
| [0004](0004-librerie-native-senza-tls.md) | Librerie native compilate dai sorgenti, senza TLS | accettata | 001, 007 |
| [0005](0005-errori-come-valori.md) | Errori come valori | accettata | 001, 008 |
| [0006](0006-path-operativi.md) | Path operativi idiomatici | accettata, decisione dell'utente | 001, 009 |
| [0007](0007-validazione-interna.md) | Validazione con un builder interno | accettata | 001, 002, 004, 007, 008 |
| [0008](0008-bus-cqs-su-misura.md) | Bus CQS su misura | accettata, decisione dell'utente | 008 |
| [0009](0009-lock-ottimistico.md) | Lock ottimistico nella unit of work | accettata | 008 |
| [0010](0010-kafka-rdkafka.md) | `rdkafka` con ack e DLQ scritti a mano | accettata | 007, 008 |
| [0011](0011-pool-dedicati.md) | Due pool dedicati per gli insight | accettata | 006 |
