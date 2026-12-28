# 003-product-reattivo: task

[Specifica](spec.md) · [Design](design.md) · [Tutti i task](../../tasks.md)

## 1. Implementazione

- [x] 1.1 Fake reattivi condivisi (`application/testing/reactive_product.rs`)
- [x] 1.2 Service e test
- [x] 1.3 Adapter SQLx con test unitari e di integrazione
- [x] 1.4 Resource REST e stream NDJSON

## 2. Verifica

- [x] 2.1 `ReactiveProductResourceE2ETest`, compresa la lettura incrociata
- [x] 2.2 Confronto con il sorgente Java e aggiornamento della matrice

## Comandi di verifica

`cargo test --lib reactive::product`, `cargo test --test database reactive_product`, `cargo test --test e2e reactive_product_resource`

## Note per la ripresa

Change completata: 48 test su 48 passati anche nella sessione principale, codice confrontato con il Java.
