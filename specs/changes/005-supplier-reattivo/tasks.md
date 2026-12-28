# 005-supplier-reattivo: task

[Specifica](spec.md) · [Design](design.md) · [Tutti i task](../../tasks.md)

## 1. Implementazione

- [x] 1.1 Fake reattivo, service e test
- [x] 1.2 Adapter asincrono con test unitari e di integrazione
- [x] 1.3 Resource REST e stream dal cursore

## 2. Verifica

- [x] 2.1 `ReactiveSupplierResourceE2ETest`
- [x] 2.2 Confronto con il sorgente Java e aggiornamento della matrice

## Comandi di verifica

`cargo test --lib reactive`, `cargo test --test database reactive_supplier`, `cargo test --test e2e reactive_supplier`

## Note per la ripresa

Change completata: 46 test su 46 passati anche nella sessione principale, codice confrontato con il Java.
