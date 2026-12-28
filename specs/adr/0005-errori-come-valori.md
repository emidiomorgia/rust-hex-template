# 0005. Errori come valori

- **Stato**: accettata
- **Data**: 2026-12-28
- **Change**: [001](../changes/001-fondamenta/design.md), [008](../changes/008-ddd-cqs/design.md)

## Contesto

L'originale usa eccezioni unchecked, comprese quelle dello store.

## Decisione

Enum `thiserror` (`DomainError`, `ApplicationError`) con gli stessi codici e messaggi. Un guasto dello store è la variante opaca `DomainError::Infrastructure`, che non cita alcuna tecnologia: serve perché alcune port repository stanno nel dominio.

## Conseguenze

Un solo punto traduce gli errori in risposte HTTP. I guasti danno 500 senza dettagli, che restano nel log.

## Alternative scartate

Un tipo di errore per port: più preciso, ma moltiplica le conversioni.
