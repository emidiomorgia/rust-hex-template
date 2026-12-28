# 005-supplier-reattivo: design

[Specifica](spec.md) · [Task](tasks.md) · [Design generale](../../design.md)

## Approccio

Stesso contratto HTTP dello stack bloccante su `/api/v1/reactive/suppliers`, servito dal runtime asincrono. Request, response, mapper e validazione si riusano senza copie.

## ADR applicati

- [ADR 0002](../../adr/0002-librerie-di-persistenza.md): Diesel e MongoDB sync, SQLx e MongoDB async

## Decisioni locali

### `try_join!` al posto di `Uni.combine()`

Le due operazioni avanzano insieme e il primo errore interrompe l'altra.

### Errori dello stream

`ndjson` attende il primo elemento prima di rispondere: un errore iniziale, per esempio MongoDB non raggiungibile, diventa una normale risposta di errore. Se l'errore arriva dopo, lo status 200 è già partito: la connessione si interrompe e l'errore va nel log, come con un `Multi` fallito.

### Scritture in un task separato

POST, PUT, PATCH e DELETE usano `blocking::detached`: se il client si disconnette, axum cancella la future della richiesta ma la scrittura arriva in fondo.

### Indici creati dal solo stack bloccante

La collection è la stessa, quindi basta una creazione all'avvio.

### `SupplierStore` nei test unitari

I test Java sostituiscono il repository Panache con un mock. Qui il confine è un trait privato con `mockall`: `persist` e `update` corrispondono a `insert_one` e `replace_one`.
