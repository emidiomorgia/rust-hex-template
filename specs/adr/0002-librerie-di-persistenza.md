# 0002. Diesel e MongoDB sync, SQLx e MongoDB async

- **Stato**: accettata, decisione dell'utente
- **Data**: 2026-12-28
- **Change**: [002](../changes/002-product-bloccante/design.md), [003](../changes/003-product-reattivo/design.md), [004](../changes/004-supplier-bloccante/design.md), [005](../changes/005-supplier-reattivo/design.md)

## Contesto

L'originale mostra ogni esempio due volte: Hibernate ORM e MongoDB Panache bloccanti, Hibernate Reactive e MongoDB Panache reattivo.

## Decisione

Stack bloccante: `diesel` con pool `r2d2` e driver `mongodb::sync`, su thread bloccanti. Stack reattivo: `sqlx` con query a runtime e driver `mongodb` asincrono.

## Conseguenze

Il contrasto tra i due stack resta reale. Il filtro sui prodotti è scritto due volte, in Diesel e in SQL; whitelist, criteri, modello, documento e query MongoDB sono condivisi. La build non richiede un database.

## Alternative scartate

Solo SQLx: un codice solo, ma si perde l'esempio bloccante. Macro SQLx verificate in compilazione: richiedono un database o file di cache nella build.
