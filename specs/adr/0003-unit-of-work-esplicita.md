# 0003. Unit of work al posto di `@Transactional`

- **Stato**: accettata
- **Data**: 2026-12-28
- **Change**: [001](../changes/001-fondamenta/design.md), [002](../changes/002-product-bloccante/design.md), [003](../changes/003-product-reattivo/design.md), [008](../changes/008-ddd-cqs/design.md)

## Contesto

Rust non ha transazioni legate al thread né JTA.

## Decisione

Una port apre la unit of work, che espone i repository. `commit` la conferma; il rilascio senza commit la annulla. Le azioni successive alla transazione si registrano con `TransactionSynchronizations`. La forma è object-safe e uguale per sync e async.

## Conseguenze

Il confine transazionale è visibile nel codice e un uso fuori transazione spesso non compila. Ogni caso d'uso deve chiamare `commit`.

## Alternative scartate

Closure `in_transaction`: con trait object e future prestate i tipi diventano molto più complessi.
