# 006-category-insights: task

[Specifica](spec.md) · [Design](design.md) · [Tutti i task](../../tasks.md)

## 1. Implementazione

- [x] 1.1 Simulatore, generatore e valori di riferimento, con test
- [x] 1.2 Pool ed `Executor`
- [x] 1.3 Service nei due stack con test su parallelismo, errori e timeout
- [x] 1.4 Adapter delle statistiche, Diesel e SQLx, con test
- [x] 1.5 REST, mapper e collegamento in `config`

## 2. Verifica

- [x] 2.1 I due test e2e; quello reattivo dopo la 003
- [x] 2.2 Confronto con il sorgente Java e aggiornamento della matrice

## Comandi di verifica

`cargo test --lib insights`, `cargo test --lib statistics`, `cargo test --test database statistics`, `cargo test --test e2e insights`

## Note per la ripresa

Change completata: con la 003 passano anche i due e2e reattivi. I valori di riferimento del simulatore vengono dalla classe Java originale (`matches_the_java_implementation`).
