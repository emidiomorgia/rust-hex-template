# 006-category-insights: specifica

[Design](design.md) · [Task](tasks.md) · [Specifica generale](../../spec.md)

## Scopo

Aggregare due operazioni parallele, una I/O bound e una CPU bound, nei due stack.

Riferimento: `*CategoryInsights*`, `application/simulation`, `config/ExecutorProducer`, `*CategoryStatistics*`. Test: sezione *Change 006* di [TEST-MATRIX.md](../../TEST-MATRIX.md).

## Requisiti

### REQ-006-01: Endpoint

DEVONO esistere `/api/v1/category-insights/{category}` e la versione sotto `/api/v1/reactive`. `simulations` va da 1.000 a 10.000.000, default 1.000.000; la categoria è non vuota e di al massimo 100 caratteri.

#### Scenario: fuori intervallo

- **QUANDO** `simulations` vale 10
- **ALLORA** la risposta è 400

### REQ-006-02: Parallelismo

Statistiche e simulazione DEVONO partire insieme.

#### Scenario: durata

- **QUANDO** entrambe impiegano un tempo simile
- **ALLORA** `totalMillis` è vicino alla più lenta, non alla somma

### REQ-006-03: Statistiche

Conteggio totale e attivi, prezzo medio, minimo e massimo con scala 2 (HALF_UP), giacenza totale; categoria senza distinguere maiuscole.

#### Scenario: categoria vuota

- **QUANDO** nessun prodotto ha quella categoria
- **ALLORA** i conteggi sono 0 e i prezzi `null`

### REQ-006-04: Simulazione

DEVE essere deterministica per categoria e dare gli stessi risultati della classe Java.

#### Scenario: confronto

- **QUANDO** si usa la stessa categoria nei due progetti
- **ALLORA** i valori arrotondati coincidono

### REQ-006-05: Errori

L'errore di un task DEVE arrivare al chiamante così com'è.

#### Scenario: timeout

- **QUANDO** si superano i 10 secondi (`INSIGHTS_TIMEOUT`)
- **ALLORA** la risposta è 503 `INSIGHTS_TIMEOUT`
