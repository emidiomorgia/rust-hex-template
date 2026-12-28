# 0010. `rdkafka` con ack e DLQ scritti a mano

- **Stato**: accettata
- **Data**: 2026-12-28
- **Change**: [007](../changes/007-kafka-product/design.md), [008](../changes/008-ddd-cqs/design.md)

## Contesto

SmallRye gestiva commit degli offset, DLQ e topic mancanti.

## Decisione

`rdkafka`: `BaseConsumer` su un thread dedicato per il bloccante, `StreamConsumer` in un task per il reattivo. L'offset avanza solo dopo la gestione o dopo la scrittura confermata in DLQ. In DLQ va il corpo originale, byte per byte.

## Conseguenze

Consegna almeno una volta. Se la DLQ non risponde si riprova, senza perdere il messaggio. Nessun outbox, come nell'originale: con il broker irraggiungibile dopo il commit l'evento si perde e resta il log.

## Alternative scartate

`rskafka`: non gestisce i consumer group.
