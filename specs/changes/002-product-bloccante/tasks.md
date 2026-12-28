# 002-product-bloccante: task

[Specifica](spec.md) · [Design](design.md) · [Tutti i task](../../tasks.md)

## 1. Implementazione

- [x] 1.1 Mapper applicativi
- [x] 1.2 Service con fake in memoria e test
- [x] 1.3 Riga, query e adapter Diesel con test
- [x] 1.4 Request, response, mapper e resource REST con OpenAPI

## 2. Verifica

- [x] 2.1 `ProductResourceE2ETest`
- [x] 2.2 Confronto con il sorgente Java e aggiornamento della matrice

## Comandi di verifica

`cargo test --lib product`, `cargo test --test database product_persistence`, `cargo test --test e2e product_resource`

## Note per la ripresa

Change completata. Il confronto con il Java ha corretto: corpo assente, scala del prezzo in risposta, vincoli nel documento OpenAPI.
