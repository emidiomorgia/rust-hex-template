# rust-hex-template

Monorepo con backend e frontend dell'applicazione catalogo: template di architettura esagonale in Rust, con una sezione
DDD + CQS, su PostgreSQL, MongoDB e Kafka. È la migrazione di `quarkus-hex-template`: stesse API, stessi dati, stessi test.

```
.
├── docker-compose.dev-runtime.yml   # solo dipendenze: PostgreSQL, MongoDB, Kafka, Redpanda Console
├── docker-compose.yml               # stack completo: dipendenze + immagini di backend e frontend
├── specs                            # specifica, design, task e ADR della migrazione (vedi specs/tasks.md)
├── src
│   ├── backend      # Rust 1.100 · axum · tokio · architettura esagonale (vedi src/backend/README.md)
│   │   ├── Cargo.toml
│   │   ├── Dockerfile           # immagine del backend (build multi-stage)
│   │   ├── migrations           # schema PostgreSQL, applicato all'avvio
│   │   └── src, tests
│   └── frontend     # React · TypeScript · Vite · shadcn/ui (vedi src/frontend/README.md)
│       └── Dockerfile           # build Node + nginx, configurazione runtime da variabili d'ambiente
└── README.md
```

## Come avviare

Tre modi, dal più leggero al più completo. In tutti, le dipendenze di runtime (PostgreSQL, MongoDB, Kafka e
Redpanda Console) vengono da un'unica definizione: `docker-compose.dev-runtime.yml`.

| Scenario                                     | Container                           | Processi locali                  |
|----------------------------------------------|-------------------------------------|----------------------------------|
| [1. Sviluppo del backend](#1-sviluppo-del-backend)                   | runtime                             | backend (`cargo run`)            |
| [2. Sviluppo del frontend](#2-sviluppo-del-frontend)                 | runtime                             | backend + frontend (`npm run dev`) |
| [3. Tutto nei container](#3-tutto-nei-container)                     | runtime + backend + frontend        | nessuno                          |

Prerequisiti: Docker con Compose v2; per gli scenari 1 e 2 `rustup` (installa da solo la versione indicata in
`rust-toolchain.toml`), un compilatore C, `make` e `perl`; Node.js 20.19+ o 22.12+ per lo scenario 2.

> Le porte sono le stesse di `quarkus-hex-template`: i due progetti non possono stare accesi insieme.

### 1. Sviluppo del backend

Dalla root del repository:

```bash
# dipendenze di runtime: --wait attende che i container siano healthy
docker compose -f docker-compose.dev-runtime.yml up -d --wait

# backend, con i valori di default che puntano ai container del compose
cd src/backend
cargo run
```

La prima compilazione richiede qualche minuto, perché costruisce anche `libpq` e `librdkafka` dai sorgenti.

| Servizio          | URL / porta                                         |
|-------------------|-----------------------------------------------------|
| Backend           | http://localhost:8080 (Swagger UI: `/swagger-ui`)   |
| Redpanda Console  | http://localhost:8081                               |
| PostgreSQL        | localhost:5432 (catalog/catalog)                    |
| MongoDB           | localhost:27017                                     |
| Kafka             | localhost:9092                                      |

A differenza di Quarkus non ci sono Dev Services né live reload: le dipendenze si avviano con il compose e dopo una
modifica si rilancia `cargo run`. I dati restano nei container finché non li rimuovi.

```bash
cargo test                                                        # unit + repository + e2e (container propri)
docker compose -f docker-compose.dev-runtime.yml down              # dalla root: ferma e rimuove le dipendenze (e i dati)
```

### 2. Sviluppo del frontend

Tre terminali, dalla root del repository:

```bash
# terminale 1: dipendenze di runtime
docker compose -f docker-compose.dev-runtime.yml up -d --wait

# terminale 2: backend su http://localhost:8080
cd src/backend
cargo run

# terminale 3: frontend in dev mode (hot reload) su http://localhost:5173
cd src/frontend
npm install                     # solo la prima volta o quando cambia package-lock.json
npm run dev
```

Apri http://localhost:5173. Il frontend chiama il backend su `http://localhost:8080`, che consente questa origine via
CORS. Per usare un altro backend copia `src/frontend/.env.example` in `src/frontend/.env.local` e cambia
`VITE_API_BASE_URL`; se cambia l'origine del frontend, aggiorna `CORS_ORIGINS` sul backend.

```bash
cd src/frontend
npm test                        # Vitest
npm run lint                    # oxlint
npm run build                   # type-check + build in dist/
```

### 3. Tutto nei container

Dalla root del repository:

```bash
docker compose up -d --build    # costruisce le immagini di frontend e backend e avvia tutto
docker compose logs -f backend  # log di un servizio
docker compose down             # ferma e rimuove i container (e i dati)
```

| Servizio          | URL / porta                                         |
|-------------------|-----------------------------------------------------|
| Frontend          | http://localhost:3000                               |
| Backend           | http://localhost:8080 (Swagger UI: `/swagger-ui`)   |
| Redpanda Console  | http://localhost:8081                               |
| PostgreSQL        | localhost:5432 (catalog/catalog)                    |
| MongoDB           | localhost:27017                                     |
| Kafka             | localhost:9092 (dai container: `kafka:29092`)       |

`docker-compose.yml` include `docker-compose.dev-runtime.yml` e aggiunge i servizi `backend` e `frontend`. I due file
usano lo stesso nome di progetto (`catalog-rust`), quindi condividono gli stessi container delle dipendenze: se le hai già
avviate per lo scenario 1 o 2, vengono riusate.

Prima di passare dallo scenario 3 a uno dei primi due ferma i container di backend e frontend, perché occupano le
porte 8080 e 3000:

```bash
docker compose stop backend frontend
```

## Documentazione

- Backend (architettura, API, Kafka, versione reattiva): [src/backend/README.md](src/backend/README.md)
- Frontend (pagine, configurazione, immagine Docker, struttura): [src/frontend/README.md](src/frontend/README.md)
- Specifica, scelte tecniche e avanzamento della migrazione: [specs/spec.md](specs/spec.md),
  [specs/design.md](specs/design.md), [specs/tasks.md](specs/tasks.md), [ADR](specs/adr/README.md)
