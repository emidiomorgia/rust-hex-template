# syntax=docker/dockerfile:1
# Immagine del backend, build multi-stage: non serve Rust sull'host.
#   docker build -t catalog-backend src/backend
#   docker run -p 8080:8080 -e DB_URL=... -e MONGO_URL=... -e KAFKA_BOOTSTRAP_SERVERS=... catalog-backend
# Variabili di configurazione: DB_URL, DB_USERNAME, DB_PASSWORD, MONGO_URL, KAFKA_BOOTSTRAP_SERVERS, CORS_ORIGINS,
# INSIGHTS_TIMEOUT, MAX_CUSTOMER_SHARE, RUST_LOG.

# --- Build ------------------------------------------------------------------
FROM rust:1.100.1-trixie AS build
WORKDIR /build
# Usa il toolchain dell'immagine, senza scaricare i componenti di rust-toolchain.toml
ENV RUSTUP_TOOLCHAIN=1.100.1
COPY . .
# Le cartelle in cache conservano le dipendenze gia' compilate: se cambia solo il codice si ricompila solo quello.
# Il binario va copiato fuori, perche' target/ non resta nell'immagine.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/build/target \
    cargo build --release --locked --bin catalog && cp target/release/catalog /catalog

# --- Runtime ----------------------------------------------------------------
FROM debian:trixie-slim
COPY --from=build /catalog /usr/local/bin/catalog
EXPOSE 8080
USER 10001
ENTRYPOINT ["catalog"]
