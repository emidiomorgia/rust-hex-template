# Istruzioni per gli agenti

Valgono per ogni agente che implementa una change. L'assegnazione (change, file scrivibili) arriva nel prompt.

## Prima di scrivere

1. Leggi `specs/spec.md`, `specs/design.md` e la cartella della change: `spec.md`, `design.md`, `tasks.md`, più gli ADR citati.
2. Leggi **tutti** i sorgenti Java della change e i relativi test, nella cartella `src/backend` del progetto `quarkus-hex-template`. È il riferimento e si legge soltanto.
3. Leggi il codice già scritto in `src/backend/src`: contratti in `application/port`, `application/exception.rs`, `application/pagination.rs`, `adapter/validation.rs`, `adapter/inbound/rest/{blocking,decimal,error,extract,ndjson,response,text}.rs`, `config/`, e il supporto in `tests/`.

## Regole

- **Scrivi solo nei file assegnati.** Un contratto condiviso sbagliato o mancante si segnala nel rapporto finale, non si modifica.
- **Fedeltà**: stesso comportamento, messaggi, codici e casi limite del Java. Nessuna funzione in più.
- **Test**: ogni test elencato in `specs/TEST-MATRIX.md` per la change va portato con lo **stesso nome**, gli stessi dati e tutte le asserzioni. Non si eliminano, accorpano, indeboliscono né ignorano (`#[ignore]`) test. Quelli su mock di Panache verificano l'SQL o il BSON generato con gli stessi parametri.
- Se un test portato fallisce, si corregge il codice, non l'asserzione. Se il conflitto è con l'originale, si riferisce.
- Commenti in italiano, brevi, sul perché; identificatori in inglese. Accenti nei commenti del codice con apostrofo, come nel resto del progetto.
- Niente `unwrap`/`expect` fuori dai test, salvo invarianti evidenti. Niente `#[allow]` per zittire clippy.
- Niente commit, niente nuove dipendenze, niente modifiche fuori da `rust-hex-template`.

## Lavoro in parallelo

Più agenti lavorano nello stesso crate. Salva file completi, che compilano. Se la compilazione fallisce **solo** in file di altri, attendi un minuto e riprova: non correggerli.
`cargo` si blocca mentre compila un altro agente: è normale. I test con Docker usano porte casuali.

## Verifica, da `src/backend`

```bash
rustfmt --edition 2024 <solo i tuoi file>
cargo clippy --all-targets -- -D warnings
cargo test --lib <filtro>
cargo test --test database <filtro>
cargo test --test e2e <filtro>
```

## Rapporto finale

Breve: file scritti; numero di test portati e passati, con l'output `test result`; ogni test adattato e perché; differenze dal Java, da riportare in `design.md`; problemi nei contratti condivisi.
