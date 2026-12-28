# 004-supplier-bloccante: design

[Specifica](spec.md) · [Task](tasks.md) · [Design generale](../../design.md)

## Approccio

`mongodb::sync` chiamato da thread bloccanti: usa internamente un runtime e non può essere invocato da un task asincrono.

## ADR applicati

- [ADR 0002](../../adr/0002-librerie-di-persistenza.md): Diesel e MongoDB sync, SQLx e MongoDB async
- [ADR 0007](../../adr/0007-validazione-interna.md): Validazione con un builder interno

## Decisioni locali

### Nessuna transazione

Come nell'originale: ogni caso d'uso scrive un solo documento.

### Query condivise con lo stack reattivo

Filtro, ordinamento, documento e indici stanno in moduli comuni. `regex::escape` sostituisce `Pattern.quote`: cambia il testo della regex, non il risultato.

### Confine per i test unitari

Il trait privato `SupplierStore` sulla collection, simulato con `mockall`, sostituisce il mock di Panache.
