# 007-kafka-product: task

[Specifica](spec.md) · [Design](design.md) · [Tutti i task](../../tasks.md)

## 1. Implementazione

- [x] 1.1 Messaggi, mapper e relativi test
- [x] 1.2 Handler di importazione nei due stack con test
- [x] 1.3 Publisher nei due stack con test; via quello provvisorio
- [x] 1.4 Consumer, DLQ e arresto ordinato, con test
- [x] 1.5 Check di readiness Kafka

## 2. Verifica

- [x] 2.1 `ProductKafkaE2ETest` e `ReactiveProductKafkaE2ETest`
- [x] 2.2 Confronto con il sorgente Java e aggiornamento della matrice

## Comandi di verifica

`cargo test --lib kafka`, `cargo test --lib imported`, `cargo test --test e2e kafka`

## Note per la ripresa

Change completata: 36 test su 36 passati anche nella sessione principale, codice confrontato con il Java. Dopo la correzione dell'avvio di Kafka gli e2e sono passati 4 volte su 4.
