# 008-ddd-cqs: task

[Specifica](spec.md) · [Design](design.md) · [Tutti i task](../../tasks.md)

## 1. Implementazione

- [x] 1.1 Dominio: aggregati, eventi, policy, errori, con test
- [x] 1.2 Contratti CQS, port, command, query e view
- [x] 1.3 Handler con store in memoria e test
- [x] 1.4 Bus e unit of work con test su PostgreSQL
- [x] 1.5 Adapter Diesel di scrittura e lettura, lock ottimistico
- [x] 1.6 Publisher degli integration event con test
- [x] 1.7 REST e mapper con test

## 2. Verifica

- [x] 2.1 `ReservationResourceE2ETest`, `ReservationKafkaE2ETest`
- [x] 2.2 Confronto con il sorgente Java e aggiornamento della matrice

## Comandi di verifica

`cargo test --lib reservation`, `cargo test --test database command_bus`, `cargo test --test database reservation`, `cargo test --test e2e reservation`

## Note per la ripresa

Change completata: 40 test su 40, più quelli aggiuntivi su bus, unit of work e lock ottimistico.
