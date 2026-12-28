# 002-product-bloccante: design

[Specifica](spec.md) · [Task](tasks.md) · [Design generale](../../design.md)

## Approccio

Service e port sono sincroni; l'adapter REST li esegue con `spawn_blocking`, equivalente del worker thread di Quarkus.

## ADR applicati

- [ADR 0002](../../adr/0002-librerie-di-persistenza.md): Diesel e MongoDB sync, SQLx e MongoDB async
- [ADR 0003](../../adr/0003-unit-of-work-esplicita.md): Unit of work al posto di `@Transactional`
- [ADR 0007](../../adr/0007-validazione-interna.md): Validazione con un builder interno

## Decisioni locali

### Nessun dirty checking

Diesel non ha entity gestite: `save` esegue INSERT o UPDATE espliciti con `RETURNING`. Un UPDATE su zero righe dà `ProductNotFound`.

### Test degli adapter senza Panache

I test unitari controllano SQL e parametri con `diesel::debug_query`. I casi `save` e `lookup` girano su PostgreSQL reale.

### Isolamento dei test

`@TestTransaction` diventa una `DieselTransaction` mai confermata.

### Backslash nei filtri

Viene raddoppiato per restare un carattere normale, come con Hibernate.

## Rischi e limiti

Fino alla 007 il publisher scrive solo un log.
