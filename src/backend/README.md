# catalog-hex-basic — Hexagonal Architecture: livello 1 e sezione DDD + CQS

Rust 1.100 (edition 2024) · axum · tokio · PostgreSQL · Diesel · SQLx · MongoDB · Kafka · rayon · OpenAPI (utoipa)

Due risorse con gli stessi casi d'uso (ricerca paginata, dettaglio, POST, PUT, PATCH, DELETE) e la stessa
struttura esagonale, ma con persistenza diversa:

| Risorsa   | Endpoint            | Driven adapter                                         | Store      |
|-----------|---------------------|--------------------------------------------------------|------------|
| Product   | `/api/v1/products`  | `adapter/outbound/persistence/postgres/diesel`         | PostgreSQL |
| Supplier  | `/api/v1/suppliers` | `adapter/outbound/persistence/mongo` (driver sincrono) | MongoDB    |

Un terzo use case, **Category insights** (`GET /api/v1/category-insights/{category}`), mostra la concorrenza:
una lettura da PostgreSQL e un calcolo CPU bound partono in parallelo, vengono attesi entrambi e i risultati sono
aggregati in un'unica risposta (vedi [Concorrenza: Category insights](#concorrenza-category-insights)).

Il confronto mostra il punto dell'architettura esagonale: dominio, port, application service e adapter REST
hanno la stessa forma; la tecnologia di persistenza è confinata nel proprio adapter di uscita.

Ogni scenario esiste in due versioni, su rotte dedicate: **bloccante** (`/api/v1/...`: Diesel, driver MongoDB sincrono,
thread bloccanti) e **reattiva** (`/api/v1/reactive/...`: SQLx, driver MongoDB asincrono, `Future`/`Stream`, runtime
tokio). Le due versioni condividono dominio, command/query/result, request/response, mapper e dati (stessa tabella,
stessa collection); cambiano solo port, service e adapter (vedi [Stack reattivo](#stack-reattivo)).

La sezione **DDD + CQS** (`/api/v1/ddd/...`, prenotazioni e giacenze) mostra il livello successivo: aggregati con
comportamento, domain service, command/query bus asincrono e domain event nella stessa transazione (vedi
[DDD + CQS](#ddd--cqs-prenotazioni-e-giacenze)). Gli altri esempi restano volutamente al livello 1.

Product scambia anche **integration event** con altri microservizi via Kafka: un consumer crea prodotti a partire
dall'evento `ProductImported` e ogni creazione di prodotto pubblica `ProductCreated` (vedi [Messaggistica Kafka](#messaggistica-kafka)).

## Struttura

I moduli ricalcano i package dell'originale Java. `in` è una parola riservata in Rust, quindi `in`/`out` sono diventati
`inbound`/`outbound`.

```
src
├── domain
│   ├── model/                         # Product, Supplier: modelli senza comportamento (no DDD)
│   ├── exception.rs                   # DomainError: codici e messaggi stabili
│   ├── shared.rs, reservation/        # DDD: AggregateRoot, aggregati, eventi, policy, repository
├── application
│   ├── port/inbound[/reactive]        # trait degli application service (driving port)
│   ├── port/outbound[/reactive]       # trait di persistenza, eventi e transazioni (driven port)
│   ├── command/, query/, dto/         # contratti dei casi d'uso
│   ├── mapper/, pagination.rs         # command -> modello -> result; PageRequest, PageResult
│   ├── service[/reactive]             # Product, Supplier, CategoryInsights
│   ├── handler[/reactive]             # importazione dei prodotti da Kafka
│   ├── simulation/                    # simulazione Monte Carlo (calcolo CPU bound)
│   ├── exception.rs                   # errore applicativo, non di dominio (timeout -> 503)
│   ├── cqs.rs, reservation/           # DDD: contratti dei bus; command, query, view, handler
│   └── testing/                       # fake in memoria, compilati solo nei test
├── adapter
│   ├── inbound/rest                   # product, supplier, insights, reservation, reactive
│   │                                  #   ognuno con request, response, mapper, resource
│   ├── inbound/health.rs              # liveness, readiness, startup
│   ├── inbound/messaging/kafka        # consumer dei prodotti importati, DLQ
│   ├── outbound/messaging/kafka       # publisher degli integration event
│   ├── outbound/persistence/postgres  # diesel (bloccante), sqlx (reattivo), query delle statistiche condivisa
│   ├── outbound/persistence/mongo     # documento, query e indici condivisi; adapter sincrono e asincrono
│   ├── outbound/bus/memory            # DDD: command e query bus
│   └── validation.rs, decimal.rs, text.rs   # vincoli, numeri JSON e testi, comuni a REST e Kafka
└── config                             # impostazioni, pool, collegamento delle dipendenze, OpenAPI
tests
├── database/                          # adapter e bus su PostgreSQL e MongoDB reali
├── e2e/                               # applicazione completa su HTTP e Kafka reali
└── common/                            # container di test
```

## Differenze tra i due adapter di persistenza

Restano tutte dentro l'adapter di uscita; port e service non le vedono.

| Aspetto              | Diesel / PostgreSQL                                | MongoDB                                                    |
|----------------------|----------------------------------------------------|------------------------------------------------------------|
| Identificativo       | `i64` da IDENTITY                                  | `ObjectId`, esposto al core come `String` opaca            |
| Id malformato        | non positivo → 400, non numerico → 404             | non può esistere → 404 (l'adapter non interroga lo store)  |
| Schema e indici      | migrazioni in `migrations/`, applicate all'avvio   | `mongo/indexes.rs`, all'avvio (operazione idempotente)     |
| Query di ricerca     | DSL Diesel con parametri                           | filtro BSON, regex con `regex::escape`                     |
| Update               | `UPDATE ... RETURNING` esplicito                   | documento riletto, copiato e riscritto                     |
| Transazioni          | unit of work aperta dal service                    | nessuna: ogni caso d'uso scrive un solo documento (atomico) |
| Unicità              | vincolo `UNIQUE` + controllo nel service           | indice unique + controllo nel service; `E11000` tradotto in `DuplicateSupplierCode` |
| Liste                | —                                                  | `categories` è un array nel documento; il filtro `category` cerca tra gli elementi |

## Cosa cambia rispetto a Quarkus

| Quarkus | Qui |
|---|---|
| CDI | dipendenze create e passate ai costruttori in `config/` |
| `@Transactional` | unit of work: `begin`, repository, `commit`; senza `commit` il rilascio annulla tutto |
| Eccezioni ed `ExceptionMapper` | `Result` con `DomainError`/`ApplicationError`; un solo punto li traduce in risposte HTTP |
| Bean Validation | trait `Validate`, stessi messaggi e stessi nomi dei campi |
| MapStruct, Lombok | funzioni di mapping che costruiscono la struct completa: un campo dimenticato non compila |
| Dev Services | `docker-compose.dev-runtime.yml` in sviluppo, `testcontainers` nei test |

Le ragioni sono negli [ADR](../../specs/adr/README.md).

## Flusso di una richiesta

```
HTTP ──► rest/product/resource ──(Request)──► mapper ──(Command/Query)──►
     ProductUseCase / ProductApplicationService ──► ProductRepository (port)
     ──► DieselProductRepository ──► PostgreSQL

HTTP ──► rest/supplier/resource ──(Request)──► mapper ──(Command/Query)──►
     SupplierUseCase / SupplierApplicationService ──► SupplierRepository (port)
     ──► SupplierPersistenceAdapter ──► MongoDB

Risalita: riga/documento ──► modello ──► application service ──► Result ──► mapper ──► Response ──► HTTP
```

Nello stack bloccante la resource sposta il caso d'uso su un thread bloccante (`rest/blocking.rs`): port e service sono
normali funzioni sincrone e non sanno nulla del runtime asincrono.

## Messaggistica Kafka

Livello 1, quindi **niente domain event**: l'application service (o l'handler) chiama direttamente la port
`ProductEventPublisher` dopo il salvataggio. Il core non sa nulla di Kafka: topic, formato JSON e chiavi sono
confinati negli adapter `adapter/inbound/messaging/kafka` e `adapter/outbound/messaging/kafka`.

```
Kafka pim.product-imported.v1 ──► consumer ──(validazione, mapper)──►
     ImportProductCommand ──► ImportProductUseCase / ProductImportedHandler ──► ProductRepository (port)
     ──► PostgreSQL
                                                        └──► ProductEventPublisher (port)

POST /api/v1/products ──► ProductApplicationService.create ──► ProductRepository ──► ProductEventPublisher (port)

ProductEventPublisher ──► publisher Kafka ──(dopo il commit)──► Kafka catalog.product-created.v1
```

| Topic                          | Direzione | Chiave | Valore                                   |
|--------------------------------|-----------|--------|------------------------------------------|
| `pim.product-imported.v1`      | ingresso  | SKU    | `ProductImported` (JSON)                 |
| `pim.product-imported.v1.dlq`  | uscita    | SKU    | messaggi scartati + header `dead-letter-*` |
| `catalog.product-created.v1`   | uscita    | SKU    | `ProductCreated` (JSON)                  |

Formato (busta comune: `eventId`, `eventType`, `occurredAt`, `data`):

```json
{ "eventId": "6f1c2a4e-…", "eventType": "ProductImported", "occurredAt": "2026-12-19T10:00:00Z",
  "data": { "sku": "SKU-1", "name": "Mouse", "description": "…", "category": "peripherals",
            "price": 19.90, "stock": 10, "active": true } }
```

`ProductCreated` ha la stessa busta; `data` contiene `id, sku, name, description, category, price, stock, active, createdAt`.

Garanzie e limiti:

- **Idempotenza del consumer**: Kafka consegna almeno una volta. Se lo SKU esiste già l'handler scarta l'evento senza
  errore, quindi una riconsegna non crea duplicati e non manda il messaggio in DLQ.
- **Messaggi non validi**: stessi vincoli della creazione via API. JSON malformato, vincoli violati o errori
  dell'handler mandano il messaggio sul topic DLQ; il consumo prosegue. Un `eventType` diverso da `ProductImported`
  viene ignorato (log).
- **Offset**: avanza solo dopo la gestione del messaggio o dopo la scrittura confermata in DLQ. Se la DLQ non risponde
  si riprova, senza perdere il messaggio.
- **Invio dopo il commit**: il publisher registra l'invio nella unit of work, che lo esegue solo a commit avvenuto; un
  rollback non emette nulla. Senza transazione invia subito.
- **Nessun outbox**: se il broker non è raggiungibile dopo il commit l'evento si perde (resta il log d'errore).
  Per una garanzia at-least-once il passo successivo è il transactional outbox.
- **Ordinamento**: chiave = SKU, quindi gli eventi dello stesso prodotto stanno nella stessa partizione.
- Anche i prodotti creati dal consumer pubblicano `ProductCreated`: per gli altri servizi una creazione è una creazione,
  qualunque sia l'origine.

## DDD + CQS: prenotazioni e giacenze

Due aggregati: `StockReservation` (un cliente prenota una quantità di uno SKU) e `StockItem` (giacenza fisica e
quantità impegnata). Ogni command modifica direttamente un solo aggregato; il secondo reagisce al domain event.

```
POST /api/v1/ddd/reservations ─► rest/reservation/resource ─► CommandBus                   ┐
  ─ dispatch(PlaceReservationCommand) ─► ReservationCommandHandler                         │
        StockReservation::place ─► ReservationPolicy (domain service)                      │ una sola
        StockReservationRepository::save ─► domain event ReservationPlaced                 │ transazione
  ─ consegna di ReservationPlaced ─► ReservationDomainEventHandler                         │
        StockItem::allocate ─► StockItemRepository::save ─► ReservationIntegrationEventPublisher
  ─ commit                                                                                 ┘
  ─ dopo il commit: Kafka catalog.stock-reservation.v1; GetReservationQuery ─► risposta 201
```

| Elemento | Dove | Ruolo |
|---|---|---|
| Aggregati | `domain/reservation` | campi privati, nessun setter, invarianti nei metodi (`0 ≤ allocated ≤ onHand`) |
| `ReservationPolicy` | `domain/reservation` | domain service: un cliente prenota al massimo il 50% della giacenza fisica di uno SKU. Servono `StockItem` e la somma delle *altre* prenotazioni, quindi l'aggregato in memoria non basta |
| Command e query | `application/reservation` | un command restituisce al più un id; la risposta HTTP viene da una query successiva |
| Handler | `application/reservation/handler` | l'application service: un `impl` per messaggio |
| Bus | `adapter/outbound/bus/memory` | trova l'handler dal tipo del messaggio; la risposta è il valore restituito dall'handler |

**Consegne asincrone nella stessa transazione.** Ogni handler gira su un thread diverso da quello del chiamante. La
transazione è un oggetto, la unit of work, che il bus apre e passa a tutti gli handler; il thread su cui girano non conta.
Command ed eventi sono consegnati in sequenza, mai in parallelo, perché condividono la stessa connessione. Il repository
affida gli eventi dell'aggregato alla unit of work, e il bus li consegna prima del commit.

Garanzie e limiti:

- **Tutto o niente**: se `StockItem` non ha merce sufficiente, l'errore nel secondo handler annulla anche la
  prenotazione e nessun messaggio parte. Vale anche per un panic.
- **Concorrenza**: la policy legge prima `StockItem`, poi la somma. Se un'altra richiesta conferma nel frattempo, il
  lock ottimistico (colonna `version`) fa fallire il salvataggio: 409 `CONCURRENT_UPDATE`, il client può riprovare.
- **Prezzo della transazione unica**: le prenotazioni dello stesso SKU competono sulla stessa riga. Con molta
  concorrenza conviene la consistenza eventuale tra i due aggregati.
- **Kafka senza outbox**: l'invio avviene dopo il commit; se il broker è giù in quel momento, l'evento si perde.
- **Bus in memoria**: nessun retry e nessuna persistenza dei messaggi.
- **Solo versione bloccante**: come nell'originale; qui si basa su Diesel.

Integration event (chiave = id prenotazione), con `eventType` `StockReservationConfirmed`, `StockReservationChanged` o
`StockReservationCancelled`. Una modifica della sola nota non genera eventi. In `StockReservationCancelled`, `quantity` è
la quantità liberata.

```json
{ "eventId": "…", "eventType": "StockReservationConfirmed", "occurredAt": "2026-12-19T10:00:00Z",
  "data": { "reservationId": "…", "sku": "SKU-1", "customerCode": "CUST-1", "quantity": 10, "available": 90 } }
```

La quota si configura con `MAX_CUSTOMER_SHARE` (default `0.5`).

## Concorrenza: Category insights

`GET /api/v1/category-insights/{category}?simulations=1000000` restituisce statistiche dei prodotti della categoria
e una stima simulata della domanda giornaliera. Le due parti sono indipendenti, quindi si calcolano in parallelo:

```
                    ┌─► db-worker  ─► CategoryStatisticsReader ─► PostgreSQL     (I/O bound)  ─┐
resource ─► service ┤                                                                         ├─► canale con scadenza ─► result
                    └─► cpu-worker ─► MonteCarloDemandSimulator                  (CPU bound)  ─┘
```

La risposta include i tempi (`statisticsMillis`, `simulationMillis`, `totalMillis`): in parallelo il totale è vicino al
più lento dei due, in sequenza sarebbe la somma.

Scelte:

- **Due pool dietro la port `Executor`** (`config/executor.rs`): il service non sa quali thread usa, e nei test riceve
  executor controllati.
  - `db-worker-N`: tanti thread quante le connessioni del pool.
  - `cpu-worker-N`: uno per core, condiviso dai due stack. Un calcolo lungo non sottrae thread alle richieste né alle query.
- **Connessione propria**: la query prende una connessione dal pool sul thread che la esegue, senza dipendere dal chiamante.
- **Errori**: l'errore di un task arriva al chiamante così com'è (es. errore del database → 500); oltre
  `INSIGHTS_TIMEOUT` (default 10 secondi) si ottiene **503 `INSIGHTS_TIMEOUT`**.
- **Simulazione**: Monte Carlo con seed derivato dalla categoria (deterministica), Box-Muller, domanda lognormale con
  stagionalità settimanale, media e deviazione standard con Welford (memoria costante). `simulations` tra 1.000 e
  10.000.000 regola il carico CPU. Generatore e seed riproducono quelli di Java, quindi i risultati coincidono.
- **Limite**: se un task fallisce o scade il timeout, l'altro non parte se era ancora in coda, ma se era già in corso
  arriva in fondo a vuoto.

## Stack reattivo

Stessi scenari, stesse regole, stesse risposte HTTP: cambia il modello di esecuzione.

| Aspetto                 | Bloccante (`/api/v1/...`)                          | Reattivo (`/api/v1/reactive/...`)                          |
|-------------------------|----------------------------------------------------|------------------------------------------------------------|
| Thread                  | uno per richiesta, bloccato sull'I/O               | runtime tokio: l'attesa dell'I/O libera il thread          |
| Tipi di ritorno         | valori                                             | `async fn` (un valore), `BoxStream` (un flusso)            |
| PostgreSQL              | Diesel, pool r2d2                                  | SQLx                                                       |
| MongoDB                 | `mongodb::sync`                                    | `mongodb`                                                  |
| Transazione             | `ProductTransactions::begin`                       | `ReactiveProductTransactions::begin`, asincrona            |
| Evento dopo il commit   | azione registrata nella unit of work               | `publish_created().await` dopo `commit().await`            |
| Kafka consumer          | `BaseConsumer` su un thread dedicato               | `StreamConsumer` in un task                                |
| Kafka producer          | invio senza attesa                                 | attende l'ack del broker                                   |
| Parallelo (insights)    | due pool e un canale con scadenza                  | `try_join!` dentro un timeout; solo la CPU va su un pool   |
| Stream                  | —                                                  | `GET .../stream` in NDJSON                                 |

Punti da sapere:

- **Lazy**: una future non fa nulla finché qualcuno non la attende, come un `Uni` senza sottoscrizione.
- **Disconnessione del client**: axum cancella la future della richiesta. Le scritture girano quindi in un task proprio,
  così commit e pubblicazione arrivano comunque a termine.
- **Ricerca**: con MongoDB lista e conteggio partono in parallelo; con PostgreSQL sono in sequenza, come nell'originale.
- **Streaming**: MongoDB emette i documenti dal cursore man mano (streaming vero con backpressure). Lo stream dei prodotti
  carica la lista e la emette a flusso: è il comportamento dell'originale, dovuto a Hibernate Reactive, anche se SQLx
  permetterebbe un cursore.
- **Mai bloccare il runtime**: tutto l'I/O reattivo è asincrono e l'unico lavoro pesante, la simulazione, va sul pool CPU.
- **Kafka**: topic dedicati (`pim.product-imported.reactive.v1` con DLQ, `catalog.product-created.reactive.v1`), così
  i due consumer non si contendono gli stessi messaggi. Stesso formato, stesse garanzie.

## Endpoint

| Metodo | Path                         | Esito                          |
|--------|------------------------------|--------------------------------|
| GET    | /api/v1/products?name=&category=&minPrice=&maxPrice=&active=&page=&size=&sort=&direction= | 200 / 400 |
| GET    | /api/v1/products/{id}        | 200 / 404                      |
| POST   | /api/v1/products             | 201 + Location / 400 / 409     |
| PUT    | /api/v1/products/{id}        | 200 / 400 / 404 / 409          |
| PATCH  | /api/v1/products/{id}        | 200 / 400 / 404 / 409          |
| DELETE | /api/v1/products/{id}        | 204 / 404                      |
| GET    | /api/v1/suppliers?name=&country=&category=&active=&page=&size=&sort=&direction= | 200 / 400 |
| GET    | /api/v1/suppliers/{id}       | 200 / 404                      |
| POST   | /api/v1/suppliers            | 201 + Location / 400 / 409     |
| PUT    | /api/v1/suppliers/{id}       | 200 / 400 / 404 / 409          |
| PATCH  | /api/v1/suppliers/{id}       | 200 / 400 / 404 / 409          |
| DELETE | /api/v1/suppliers/{id}       | 204 / 404                      |
| GET    | /api/v1/category-insights/{category}?simulations= | 200 / 400 / 503 |
| *      | /api/v1/reactive/products, /api/v1/reactive/products/{id} | stessi verbi ed esiti di /api/v1/products |
| GET    | /api/v1/reactive/products/stream?…  (NDJSON)  | 200 / 400 (filtri e ordinamento, senza paginazione) |
| *      | /api/v1/reactive/suppliers, /api/v1/reactive/suppliers/{id} | stessi verbi ed esiti di /api/v1/suppliers |
| GET    | /api/v1/reactive/suppliers/stream?… (NDJSON)  | 200 / 400                      |
| GET    | /api/v1/reactive/category-insights/{category}?simulations= | 200 / 400 / 503 |
| GET    | /api/v1/ddd/reservations?sku=&customerCode=&page=&size=&sort=&direction= | 200 / 400 |
| GET    | /api/v1/ddd/reservations/{id} | 200 / 404                     |
| POST   | /api/v1/ddd/reservations     | 201 + Location / 400 / 404 / 409 / 422 |
| PUT, PATCH | /api/v1/ddd/reservations/{id} | 200 / 400 / 404 / 409 / 422 |
| DELETE | /api/v1/ddd/reservations/{id} | 204 / 404 / 409               |
| GET    | /api/v1/ddd/stock-items?sku=&page=&size= | 200 / 400          |
| POST   | /api/v1/ddd/stock-items      | 201 / 400 / 409                |
| PATCH  | /api/v1/ddd/stock-items/{sku} | 200 / 400 / 404 / 409 / 422   |
| GET    | /health, /health/live, /health/ready, /health/started | 200 / 503 |
| GET    | /openapi.json, /swagger-ui   |                                |

Fornitori: `country` è un codice ISO a 2 lettere (salvato maiuscolo); email e categorie sono salvate minuscole,
categorie senza duplicati. In PATCH `categories`, se presente, sostituisce l'intero elenco.

## Comandi

Prerequisiti: `rustup`, compilatore C, `make` e `perl`; Docker per i test con database ed e2e.
Tutti i comandi vanno eseguiti dalla cartella `src/backend`.

```bash
docker compose -f ../../docker-compose.dev-runtime.yml up -d --wait && cargo run   # avvio; Swagger UI su http://localhost:8080/swagger-ui
cargo test --lib                # solo unit test, nessun Docker
cargo test --test database      # solo adapter e bus (PostgreSQL e MongoDB in container)
cargo test --test e2e           # solo e2e (anche Kafka in container)
cargo test                      # tutto
cargo fmt --check && cargo clippy --all-targets -- -D warnings
docker build -t catalog-backend .   # immagine (Dockerfile multi-stage); stack completo: docker compose up dalla root
```

Configurazione con variabili d'ambiente; i default puntano al compose delle dipendenze:

| Variabile | Default |
|---|---|
| `HTTP_ADDR` | `0.0.0.0:8080` |
| `DB_URL` | `postgresql://localhost:5432/catalog`, unico per i due stack |
| `DB_USERNAME`, `DB_PASSWORD` | `catalog`, `catalog` |
| `MONGO_URL` | `mongodb://localhost:27017` |
| `KAFKA_BOOTSTRAP_SERVERS` | `localhost:9092` |
| `CORS_ORIGINS` | `http://localhost:5173,http://localhost:4173,http://localhost:3000` |
| `INSIGHTS_TIMEOUT` | `10` (secondi) |
| `MAX_CUSTOMER_SHARE` | `0.5` |
| `RUST_LOG` | `info` |

**TLS.** `libpq` e `librdkafka` sono compilate dai sorgenti senza OpenSSL, per non richiedere librerie di sistema. Se
PostgreSQL o Kafka richiedono TLS, in `Cargo.toml` usa `pq-sys` con la feature `bundled` (Diesel), aggiungi a `sqlx` una
feature `tls-*` e a `rdkafka` la feature `ssl` o `ssl-vendored`.

Per pubblicare un messaggio di prova sul topic in ingresso si usa Redpanda Console, su `http://localhost:8081`.

## Test

I test portano gli stessi nomi, dati e asserzioni dell'originale Java. La corrispondenza completa, con gli adattamenti, è
in [TEST-MATRIX.md](../../specs/TEST-MATRIX.md).

| Livello                  | Dove                                         | Strumenti                                     |
|--------------------------|----------------------------------------------|-----------------------------------------------|
| Dominio                  | `domain/reservation`                         | store in memoria                              |
| Application service, handler | `application/service`, `application/handler`, `application/reservation/handler` | fake in memoria, `MutableClock` |
| Mapper e query           | accanto al codice                            | SQL e BSON generati                           |
| Adapter, unit            | accanto al codice                            | `diesel::debug_query`, `mockall`              |
| Adapter, integrazione    | `tests/database`                             | PostgreSQL 17 e MongoDB 8 in container        |
| Bus                      | `tests/database/command_bus.rs`              | transazione PostgreSQL reale                  |
| E2E                      | `tests/e2e`                                  | applicazione completa, HTTP e Kafka reali     |

- **Unit**: nei moduli `tests` accanto al codice. I service sono provati con un fake in memoria della port di uscita e un
  `Clock` controllabile. I fake reattivi delegano a quelli bloccanti. I test di parallelismo degli insight usano task che
  si aspettano a vicenda: in sequenza fallirebbero.
- **Adapter, unit**: verificano la logica dell'adapter (SQL o filtro BSON generati, whitelist e direzione
  dell'ordinamento, paginazione, mappatura, traduzione degli errori), non che la query funzioni davvero sullo store.
- **Adapter, integrazione**: su PostgreSQL i test bloccanti girano in una transazione mai confermata; su MongoDB ogni
  test marca i propri documenti con una categoria univoca e li cancella alla fine.
- **E2E**: coprono tutti i verbi, i filtri, la paginazione, gli errori, gli health check, il documento OpenAPI, la lettura
  incrociata tra i due stack, le prenotazioni concorrenti e lo scambio di messaggi Kafka, DLQ compresa.
- Ogni binario di test avvia i propri container una sola volta, su porte casuali, e li rimuove all'uscita.
