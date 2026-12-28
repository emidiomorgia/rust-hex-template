# 006-category-insights: design

[Specifica](spec.md) · [Task](tasks.md) · [Design generale](../../design.md)

## Approccio

Il service conosce solo la port `Executor`. Bloccante: fork sui due pool e join su un canale con scadenza. Reattivo: la query è una future, la simulazione passa al pool CPU e risponde con un `oneshot`; `try_join!` dentro un timeout.

## ADR applicati

- [ADR 0011](../../adr/0011-pool-dedicati.md): Due pool dedicati per gli insight

## Decisioni locali

### Stesso generatore casuale di Java

Sono riprodotti `String.hashCode` e `SplittableRandom`. Le funzioni trigonometriche possono differire nell'ultima cifra binaria: il confronto avviene dopo l'arrotondamento.

### Una sola query aggregata

SQL e conversione della riga sono condivisi da Diesel e SQLx (`postgres/statistics.rs`), come `CategoryStatisticsQuery`.

## Rischi e limiti

Un calcolo già partito arriva in fondo anche dopo un errore o un timeout.
