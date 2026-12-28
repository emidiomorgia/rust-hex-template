# 0004. Librerie native compilate dai sorgenti, senza TLS

- **Stato**: accettata
- **Data**: 2026-12-28
- **Change**: [001](../changes/001-fondamenta/design.md), [007](../changes/007-kafka-product/design.md)

## Contesto

Sulla macchina di sviluppo mancano `cmake`, `libpq` e gli header di zlib e OpenSSL.

## Decisione

`pq-sys` con `bundled_without_openssl` e `rdkafka` con `libz-static`: bastano compilatore C, `make` e `perl`.

## Conseguenze

Build riproducibile senza pacchetti di sistema. PostgreSQL e Kafka si raggiungono senza TLS; il README indica le feature da attivare.

## Alternative scartate

Librerie di sistema: build più rapida, ma dipende dalla macchina.
