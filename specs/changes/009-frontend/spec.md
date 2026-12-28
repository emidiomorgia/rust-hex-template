# 009-frontend: specifica

[Design](design.md) · [Task](tasks.md) · [Specifica generale](../../spec.md)

## Scopo

Lo stesso frontend dell'originale, puntato al backend Rust.

Riferimento: `src/frontend`. Test: sezione *Change 009* di [TEST-MATRIX.md](../../TEST-MATRIX.md).

## Requisiti

### REQ-009-01: Copia

DEVONO essere copiati i file tracciati da git, senza `node_modules` né build.

#### Scenario: confronto

- **QUANDO** si esegue `diff -r` con l'originale
- **ALLORA** le sole differenze sono quelle previste qui

### REQ-009-02: Path operativi

I link DEVONO aprire `/health`, `/swagger-ui`, `/openapi.json`.

#### Scenario: stato del backend

- **QUANDO** si apre il dettaglio dello stato
- **ALLORA** si apre `/health`

### REQ-009-03: Testi

I testi che citano Quarkus, Java o `mvn` DEVONO descrivere il backend Rust.

#### Scenario: home

- **QUANDO** si apre la home
- **ALLORA** la descrizione cita il backend Rust

### REQ-009-04: Test

I 25 test Vitest DEVONO passare; cambia solo il path di health nel mock di `App.test.tsx`.

#### Scenario: esecuzione

- **QUANDO** si lancia `npm test`
- **ALLORA** tutti i test passano
