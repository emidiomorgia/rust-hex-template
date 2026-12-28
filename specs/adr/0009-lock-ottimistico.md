# 0009. Lock ottimistico nella unit of work

- **Stato**: accettata
- **Data**: 2026-12-28
- **Change**: [008](../changes/008-ddd-cqs/design.md)

## Contesto

Hibernate conserva nella sessione la versione letta di ogni entity. Diesel non ha una sessione.

## Decisione

La unit of work conserva la **prima** versione letta di ogni aggregato e l'UPDATE filtra su quella. Zero righe aggiornate → `CONCURRENT_UPDATE`. Il dominio non conosce la versione.

## Conseguenze

La quota per cliente resta protetta anche con letture ripetute nella stessa transazione. Ogni salvataggio passa dalla unit of work.

## Alternative scartate

Versione nell'aggregato: più semplice, ma porta un dettaglio di persistenza nel dominio. `SELECT FOR UPDATE`: cambia il comportamento sotto concorrenza.
