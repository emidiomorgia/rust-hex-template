# 008-ddd-cqs: design

[Specifica](spec.md) · [Task](tasks.md) · [Design generale](../../design.md)

## Approccio

Un command modifica solo `StockReservation`; `StockItem` cambia in reazione al domain event, nella stessa transazione. `ReservationPolicy` legge prima lo `StockItem`, poi la somma: è l'ordine che rende efficace il lock ottimistico.

## ADR applicati

- [ADR 0003](../../adr/0003-unit-of-work-esplicita.md): Unit of work al posto di `@Transactional`
- [ADR 0005](../../adr/0005-errori-come-valori.md): Errori come valori
- [ADR 0008](../../adr/0008-bus-cqs-su-misura.md): Bus CQS su misura
- [ADR 0009](../../adr/0009-lock-ottimistico.md): Lock ottimistico nella unit of work
- [ADR 0010](../../adr/0010-kafka-rdkafka.md): `rdkafka` con ack e DLQ scritti a mano

## Decisioni locali

### Repository che raccolgono gli eventi

`save` e `delete` prelevano gli eventi dall'aggregato e li accodano nella unit of work, da cui il bus li consegna prima del commit.

### Command oltre la disconnessione

Il bus lavora in un task proprio: se il client si disconnette la transazione arriva comunque a commit o rollback.

### Solo stack bloccante

Come nell'originale.
