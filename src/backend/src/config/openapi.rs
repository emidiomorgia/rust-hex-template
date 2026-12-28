use utoipa::OpenApi;

/// Metadati globali OpenAPI. Documento su `/openapi.json`, UI su `/swagger-ui`.
#[derive(OpenApi)]
#[openapi(
    info(
        title = "Catalog API",
        version = "1.0.0",
        description = "Hexagonal Architecture: esempi di livello 1 (senza DDD e CQS) e una sezione DDD + CQS. \
Prodotti su PostgreSQL, fornitori su MongoDB, insight di categoria calcolati in parallelo. \
Ogni risorsa esiste in versione bloccante (/api/v1/...) e reattiva (/api/v1/reactive/...); \
prenotazioni e giacenze mostrano DDD + CQS (/api/v1/ddd/...).",
        contact(name = "Team Catalog", email = "team@example.com")
    ),
    tags(
        (name = "Products", description = "Gestione del catalogo prodotti"),
        (name = "Suppliers", description = "Gestione dei fornitori"),
        (name = "Category insights", description = "Statistiche e simulazione della domanda per categoria"),
        (name = "Products (reactive)", description = "Catalogo prodotti con SQLx e async/await"),
        (name = "Suppliers (reactive)", description = "Fornitori con il driver MongoDB asincrono"),
        (name = "Category insights (reactive)", description = "Statistiche e simulazione con try_join!"),
        (name = "Stock reservations (DDD + CQS)", description = "Prenotazioni e giacenze: due aggregati, command/query bus")
    )
)]
pub struct ApiDoc;
