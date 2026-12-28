# 0011. Due pool dedicati per gli insight

- **Stato**: accettata
- **Data**: 2026-12-28
- **Change**: [006](../changes/006-category-insights/design.md)

## Contesto

L'originale separa il lavoro I/O bound (ManagedExecutor) da quello CPU bound (pool fisso).

## Decisione

La port `Executor` ha due istanze: `db-worker-`, con tanti thread quante le connessioni, e `cpu-worker-`, uno per core, condiviso dai due stack.

## Conseguenze

Un calcolo pesante non toglie thread alle query né alle richieste. Un calcolo già partito arriva in fondo, come nell'originale.

## Alternative scartate

Pool bloccante di Tokio per le query: il thread della richiesta ne occupa già uno in attesa e sotto carico i task non troverebbero posto.
