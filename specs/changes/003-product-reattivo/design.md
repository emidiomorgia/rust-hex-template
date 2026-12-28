# 003-product-reattivo: design

[Specifica](spec.md) · [Task](tasks.md) · [Design generale](../../design.md)

## Approccio

Stesso contratto HTTP dello stack bloccante su `/api/v1/reactive/products`, servito dal runtime asincrono. Request, response, mapper e validazione si riusano senza copie.

## ADR applicati

- [ADR 0002](../../adr/0002-librerie-di-persistenza.md): Diesel e MongoDB sync, SQLx e MongoDB async
- [ADR 0003](../../adr/0003-unit-of-work-esplicita.md): Unit of work al posto di `@Transactional`

## Decisioni locali

### `Uni` e `Multi` diventano `Future` e `Stream`

Anche una future Rust è lazy: i test sulla laziness restano validi. `async-trait` permette di usare le port come trait object.

### Scritture in un task separato

Se il client si disconnette, axum cancella la future dell'handler: le scritture passano da `blocking::detached`.

### Stream dalla lista

L'originale carica la lista e la emette a flusso, perché Hibernate Reactive non ha cursori. Si mantiene lo stesso comportamento.

### Scala del prezzo

SQLx non conserva la scala di `NUMERIC` (19.90 verrebbe letto come 19.9000): l'adapter riporta il prezzo letto a 2 decimali, la scala della colonna. `save` restituisce invece il prezzo ricevuto, come l'adapter Diesel. Le statistiche arrotondano già a 2 decimali nella conversione condivisa.

### Transazione condivisa con il repository

Le port usano `&self`, quindi la unit of work tiene la transazione SQLx in `Arc<Mutex<Option<Transaction>>>`. Rilasciata senza `commit`, esegue il rollback. Dopo il commit ogni uso dà `IllegalState`.

### `delete` di un id inesistente

Conferma la transazione, senza effetti, e poi restituisce `ProductNotFound`, come il Java reattivo.
