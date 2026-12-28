# 0006. Path operativi idiomatici

- **Stato**: accettata, decisione dell'utente
- **Data**: 2026-12-28
- **Change**: [001](../changes/001-fondamenta/design.md), [009](../changes/009-frontend/design.md)

## Contesto

Quarkus espone health, OpenAPI e Swagger UI sotto `/q`.

## Decisione

`/health`, `/openapi.json`, `/swagger-ui`. I path `/api/v1/**` non cambiano.

## Conseguenze

Il frontend cambia solo nei link. Health UI non ha equivalente: si apre il JSON di `/health`.

## Alternative scartate

Mantenere `/q/**`: zero modifiche al frontend, ma path senza senso fuori da Quarkus.
