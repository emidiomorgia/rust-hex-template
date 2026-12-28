use std::sync::{Arc, Mutex, PoisonError};

use diesel::PgConnection;
use diesel::connection::{AnsiTransactionManager, TransactionManager};

use super::{PgPool, PgPooledConnection, db_error};
use crate::application::port::outbound::{
    TransactionCallback, TransactionOutcome, TransactionSynchronizations,
};
use crate::domain::exception::DomainError;

/// Da dove un repository prende la connessione: dal pool (una per operazione, in autocommit) oppure
/// dalla transazione aperta, condivisa da tutti i repository della stessa unit of work.
#[derive(Clone)]
pub enum ConnectionSource {
    Pool(PgPool),
    Transaction(Arc<DieselTransaction>),
}

impl ConnectionSource {
    pub fn with<T>(
        &self,
        work: impl FnOnce(&mut PgConnection) -> Result<T, DomainError>,
    ) -> Result<T, DomainError> {
        match self {
            Self::Pool(pool) => {
                let mut connection = pool.get().map_err(DomainError::infrastructure)?;
                work(&mut connection)
            }
            Self::Transaction(transaction) => transaction.with(work),
        }
    }
}

/// Transazione Diesel aperta, con le azioni da eseguire a transazione conclusa.
/// Rilasciata senza `commit` fa rollback, anche in caso di panic.
pub struct DieselTransaction {
    /// `None` a transazione conclusa.
    connection: Mutex<Option<PgPooledConnection>>,
    callbacks: Mutex<Vec<TransactionCallback>>,
}

impl DieselTransaction {
    pub fn begin(pool: &PgPool) -> Result<Arc<Self>, DomainError> {
        let mut connection = pool.get().map_err(DomainError::infrastructure)?;
        AnsiTransactionManager::begin_transaction(&mut *connection).map_err(db_error)?;
        Ok(Arc::new(Self {
            connection: Mutex::new(Some(connection)),
            callbacks: Mutex::new(Vec::new()),
        }))
    }

    pub fn with<T>(
        &self,
        work: impl FnOnce(&mut PgConnection) -> Result<T, DomainError>,
    ) -> Result<T, DomainError> {
        let mut guard = self
            .connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let connection = guard
            .as_mut()
            .ok_or_else(|| DomainError::IllegalState("Transaction already completed".into()))?;
        work(connection)
    }

    pub fn commit(&self) -> Result<(), DomainError> {
        let mut connection = self
            .take_connection()
            .ok_or_else(|| DomainError::IllegalState("Transaction already completed".into()))?;
        let result = AnsiTransactionManager::commit_transaction(&mut *connection);
        // La connessione torna al pool prima delle azioni successive al commit
        drop(connection);
        self.complete(match result {
            Ok(()) => TransactionOutcome::Committed,
            Err(_) => TransactionOutcome::RolledBack,
        });
        result.map_err(db_error)
    }

    fn take_connection(&self) -> Option<PgPooledConnection> {
        self.connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }

    fn complete(&self, outcome: TransactionOutcome) {
        let callbacks = std::mem::take(
            &mut *self
                .callbacks
                .lock()
                .unwrap_or_else(PoisonError::into_inner),
        );
        for callback in callbacks {
            callback(outcome);
        }
    }
}

impl TransactionSynchronizations for DieselTransaction {
    fn register(&self, callback: TransactionCallback) {
        self.callbacks
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(callback);
    }
}

impl Drop for DieselTransaction {
    fn drop(&mut self) {
        if let Some(mut connection) = self.take_connection() {
            if let Err(error) = AnsiTransactionManager::rollback_transaction(&mut *connection) {
                tracing::warn!(%error, "Rollback fallito");
            }
            drop(connection);
            self.complete(TransactionOutcome::RolledBack);
        }
    }
}
