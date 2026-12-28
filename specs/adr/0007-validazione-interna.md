# 0007. Validazione con un builder interno

- **Stato**: accettata
- **Data**: 2026-12-28
- **Change**: [001](../changes/001-fondamenta/design.md), [002](../changes/002-product-bloccante/design.md), [004](../changes/004-supplier-bloccante/design.md), [007](../changes/007-kafka-product/design.md), [008](../changes/008-ddd-cqs/design.md)

## Contesto

Il crate `validator` non copre `@Digits` né i vincoli sugli elementi di una lista, e non produce il percorso `metodo.parametro.campo`.

## Decisione

Un piccolo builder in `adapter/validation.rs`, condiviso da REST e Kafka, riproduce vincoli e messaggi di Bean Validation. I campi obbligatori delle request sono `Option`, così tutte le violazioni escono insieme.

## Conseguenze

Stesse risposte 400 dell'originale; i vincoli sono codice e non annotazioni.

## Alternative scartate

Crate `validator`: meno codice, ma risposte diverse.
