# 010-container-e-docs: task

[Specifica](spec.md) · [Design](design.md) · [Tutti i task](../../tasks.md)

## 1. Implementazione

- [x] 1.1 Dockerfile e `.dockerignore`
- [x] 1.2 `docker-compose.yml`
- [x] 1.3 README della root e del backend

## 2. Verifica

- [x] 2.1 Confronto tra test Java, matrice e test eseguiti
- [x] 2.2 Revisione completa rispetto al sorgente Java
- [x] 2.3 Prova dello stack completo dal browser

## Comandi di verifica

I comandi di [design.md](../../design.md#comandi-di-verifica), poi `docker compose up -d --build`

## Note per la ripresa

Change completata.

- Stack avviato con `docker compose up -d --build`; dal browser provati prodotti (elenco e stream NDJSON), CRUD dei fornitori, insight e prenotazioni, con gli eventi visibili in Redpanda Console.
- Le 37 rotte del documento OpenAPI coincidono con quelle delle resource Java. Ogni test Java ha la sua riga in matrice, in stato `passa`.
- Al primo avvio, prima che esistano i topic, il log riporta `UnknownTopicOrPartition`: è atteso, i consumer creano i topic e proseguono.
