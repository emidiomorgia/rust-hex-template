# 0001. Crate unico a moduli

- **Stato**: accettata, decisione dell'utente
- **Data**: 2026-12-28
- **Change**: [001](../changes/001-fondamenta/design.md)

## Contesto

L'originale è un solo modulo Maven, con i livelli esagonali separati per package. In Rust si poteva scegliere un workspace, con un crate per livello.

## Decisione

Un solo crate; i moduli ricalcano i package Java. `domain` non importa nulla dagli altri moduli, `application` importa solo `domain`.

## Conseguenze

Struttura riconoscibile da chi conosce l'originale e una sola compilazione. Le dipendenze tra livelli restano una convenzione, come in Java: il compilatore non le impone.

## Alternative scartate

Workspace con un crate per livello: più rigore, ma struttura diversa dall'originale.
