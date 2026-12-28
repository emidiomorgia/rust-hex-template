# 010-container-e-docs: design

[Specifica](spec.md) · [Task](tasks.md) · [Design generale](../../design.md)

## Approccio

Compose riprende servizi, immagini e porte dell'originale; il backend sostituisce solo la propria immagine.

## ADR applicati

- [ADR 0004](../../adr/0004-librerie-native-senza-tls.md): Librerie native compilate dai sorgenti, senza TLS

## Decisioni locali

### Nome di progetto `catalog-rust`

Con lo stesso nome i due progetti condividerebbero container e tabelle, già create da Flyway, e le migrazioni fallirebbero.

### Immagine finale Debian slim

Il binario dipende dalla glibc. Alpine richiederebbe una compilazione musl delle librerie C.

## Rischi e limiti

I due stack usano le stesse porte e non possono stare accesi insieme.
