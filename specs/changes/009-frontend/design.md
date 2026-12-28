# 009-frontend: design

[Specifica](spec.md) · [Task](tasks.md) · [Design generale](../../design.md)

## Approccio

Copia con adattamento minimo. Il frontend verifica anche la compatibilità delle API: ogni altra modifica necessaria indicherebbe un difetto del backend.

## ADR applicati

- [ADR 0006](../../adr/0006-path-operativi.md): Path operativi idiomatici

## Decisioni locali

### Formato degli errori invariato

Il backend conserva il formato di Quarkus, quindi `toApiError` non cambia.
