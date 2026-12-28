# 0008. Bus CQS su misura

- **Stato**: accettata, decisione dell'utente
- **Data**: 2026-12-28
- **Change**: [008](../changes/008-ddd-cqs/design.md)

## Contesto

L'originale usa eventi CDI asincroni: il messaggio trasporta la risposta con `reply()` e la transazione JTA viene sospesa e ripresa sui vari thread.

## Decisione

`Command` e `Query` hanno un tipo associato `Response`, che è il valore di ritorno dell'handler. Gli handler si registrano per `TypeId`. Il bus apre la unit of work e la passa a ogni handler. Ogni consegna è un `spawn_blocking` distinto, atteso prima del successivo; un panic equivale a un errore.

## Conseguenze

Restano le garanzie dell'originale: altri thread, consegna in sequenza, una transazione, rollback completo. Un messaggio senza handler è un errore a runtime; un doppio handler ferma l'avvio invece del primo invio.

## Alternative scartate

Crate esterni di mediator: nessuno gestisce la transazione condivisa con i domain event.
