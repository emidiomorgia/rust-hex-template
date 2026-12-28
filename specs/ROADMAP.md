# Roadmap

Avanzamento della migrazione. Stato, dipendenze e assegnazioni: [tasks.md](tasks.md).

<!-- grafici:inizio -->

_Generato da `specs/update_roadmap.py` il 28/12/2026 alle 23:11. Non modificare a mano._

## Statistiche

| | Fatto | Totale | | |
|---|---:|---:|---|---:|
| Change completate | 10 | 10 | `████████████████████` | 100% |
| Passi | 69 | 69 | `████████████████████` | 100% |
| Test che passano | 386 | 386 | `████████████████████` | 100% |
| **Totale (passi + test)** | 455 | 455 | `████████████████████` | 100% |

Test scritti ma non ancora eseguiti: 0.

| Change | Passi | Test | Avanzamento | | Stato |
|---|---:|---:|---|---:|---|
| 001-fondamenta | 12/12 | 6/6 | `██████████` | 100% | completata |
| 002-product-bloccante | 6/6 | 70/70 | `██████████` | 100% | completata |
| 003-product-reattivo | 6/6 | 48/48 | `██████████` | 100% | completata |
| 004-supplier-bloccante | 6/6 | 73/73 | `██████████` | 100% | completata |
| 005-supplier-reattivo | 5/5 | 46/46 | `██████████` | 100% | completata |
| 006-category-insights | 7/7 | 42/42 | `██████████` | 100% | completata |
| 007-kafka-product | 7/7 | 36/36 | `██████████` | 100% | completata |
| 008-ddd-cqs | 9/9 | 40/40 | `██████████` | 100% | completata |
| 009-frontend | 5/5 | 25/25 | `██████████` | 100% | completata |
| 010-container-e-docs | 6/6 | 0/0 | `██████████` | 100% | completata |

## Burndown

```mermaid
xychart-beta
    title "Lavoro residuo: passi + test"
    x-axis ["28/12 22:14", "28/12 22:25", "28/12 22:26", "28/12 22:29", "28/12 22:34", "28/12 22:43", "28/12 22:44", "28/12 22:49", "28/12 22:50", "28/12 22:57", "28/12 23:03", "28/12 23:11"]
    y-axis "Residuo" 0 --> 453
    bar [453, 445, 438, 388, 382, 369, 183, 179, 176, 67, 4, 0]
    line [453, 445, 438, 388, 382, 369, 183, 179, 176, 67, 4, 0]
```

## Gantt

```mermaid
gantt
    title Change nel tempo
    dateFormat YYYY-MM-DDTHH:mm
    axisFormat %d/%m %H:%M
    section 001
    fondamenta :done, c001, 2026-12-28T22:14, 2026-12-28T23:03
    section 002
    product-bloccante :done, c002, 2026-12-28T22:26, 2026-12-28T22:43
    section 003
    product-reattivo :done, c003, 2026-12-28T22:44, 2026-12-28T22:57
    section 004
    supplier-bloccante :done, c004, 2026-12-28T22:26, 2026-12-28T22:43
    section 005
    supplier-reattivo :done, c005, 2026-12-28T22:44, 2026-12-28T22:57
    section 006
    category-insights :done, c006, 2026-12-28T22:29, 2026-12-28T22:57
    section 007
    kafka-product :done, c007, 2026-12-28T22:44, 2026-12-28T23:03
    section 008
    ddd-cqs :done, c008, 2026-12-28T22:34, 2026-12-28T23:03
    section 009
    frontend :done, c009, 2026-12-28T22:26, 2026-12-28T22:29
    section 010
    container-e-docs :done, c010, 2026-12-28T22:49, 2026-12-28T23:11
```

Le barre future sono una **proiezione** al ritmo misurato finora (0.2 minuti per passo o test, pause escluse), non una scadenza.

<!-- grafici:fine -->
