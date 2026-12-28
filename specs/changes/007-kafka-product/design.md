# 007-kafka-product: design

[Specifica](spec.md) · [Task](tasks.md) · [Design generale](../../design.md)

## Approccio

Bloccante: `BaseConsumer` su un thread dedicato. Reattivo: `StreamConsumer` in un task. È la stessa differenza tra `@Blocking` e `Uni<Void>`.

## ADR applicati

- [ADR 0004](../../adr/0004-librerie-native-senza-tls.md): Librerie native compilate dai sorgenti, senza TLS
- [ADR 0007](../../adr/0007-validazione-interna.md): Validazione con un builder interno
- [ADR 0010](../../adr/0010-kafka-rdkafka.md): `rdkafka` con ack e DLQ scritti a mano

## Decisioni locali

### Azioni dopo il commit

Bloccante: il publisher registra l'invio nella unit of work, come la `Synchronization` JTA. Reattivo: il service chiama il publisher dopo `commit().await`.

### Topic non ancora esistenti

librdkafka aggiorna i metadati ogni 5 minuti: l'intervallo si riduce e l'errore di topic sconosciuto non ferma il consumer.

### Header della DLQ

`dead-letter-exception-class-name` e `dead-letter-cause-class-name` contengono codici stabili (`CONSTRAINT_VIOLATION`, `UNREADABLE_MESSAGE`, `PANIC` o il codice di dominio), perché le classi Java non esistono. Con un JSON malformato in DLQ va il corpo originale, che in Java diventava `null`; l'errore di parsing è in `dead-letter-cause` e gli header `deserialization-failure-*` non ci sono.

### Arresto

I consumer partono in `App::serve`. All'arresto finiscono il messaggio in corso (al massimo 20 secondi), poi il producer completa gli invii (al massimo 10). Una scrittura in DLQ non confermata lascia fermo l'offset: il messaggio sarà riconsegnato.

### Producer

Attende tutte le repliche (`acks=all`, SmallRye usa 1). Il partizionamento è `murmur2`, compatibile con i producer Java.

### Avvio di Kafka nei test

`tests/common/kafka.rs` ripete l'avvio fino a 3 volte: Docker a volte pubblica la porta in ritardo e il container falliva con `PortNotPublished`.

## Rischi e limiti

- Se la DLQ rifiuta sempre un messaggio, la partizione resta ferma a riprovare: è il prezzo del non perderlo.
- Con il broker irraggiungibile una richiesta reattiva può attendere fino a 120 secondi, il `delivery.timeout.ms` di Java. Dedotto dalla configurazione, non provato.
- Nessun outbox, come nell'originale: con il broker irraggiungibile dopo il commit l'evento si perde.
