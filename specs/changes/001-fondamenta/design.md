# 001-fondamenta: design

[Specifica](spec.md) · [Task](tasks.md) · [Design generale](../../design.md)

## Approccio

`config/app.rs` crea tutte le dipendenze e le passa ai costruttori. I contratti condivisi (port, errori, paginazione, estrattori REST) stanno in moduli che le altre change usano senza modificarli.

## ADR applicati

- [ADR 0001](../../adr/0001-crate-unico.md): Crate unico a moduli
- [ADR 0003](../../adr/0003-unit-of-work-esplicita.md): Unit of work al posto di `@Transactional`
- [ADR 0004](../../adr/0004-librerie-native-senza-tls.md): Librerie native compilate dai sorgenti, senza TLS
- [ADR 0005](../../adr/0005-errori-come-valori.md): Errori come valori
- [ADR 0006](../../adr/0006-path-operativi.md): Path operativi idiomatici
- [ADR 0007](../../adr/0007-validazione-interna.md): Validazione con un builder interno

## Decisioni locali

### Una sola configurazione PostgreSQL

`DB_URL` in formato `postgresql://` serve a entrambi i driver: `DB_REACTIVE_URL` e il prefisso `jdbc:` non servono. `INSIGHTS_TIMEOUT` e `MAX_CUSTOMER_SHARE` sostituiscono le property. I profili Quarkus non hanno equivalente.

### Container di test

`testcontainers` sostituisce i Dev Services. Due binari: `database` (adapter e bus, come il tag JUnit originale) ed `e2e`. Ognuno avvia i propri container una sola volta, su porte casuali, e li rimuove all'uscita. L'endpoint Docker si legge dal contesto attivo.

### Decimali JSON senza `f64`

Con `serde_json/arbitrary_precision` un prezzo come `89.90` conserva cifre e scala nelle due direzioni, come `BigDecimal` con Jackson.

### Path degli errori

Il gestore non conosce il path: un middleware completa il corpo degli errori.

## Rischi e limiti

Un numero o un booleano passato come stringa nel JSON è rifiutato con 400, mentre Jackson lo converte.
