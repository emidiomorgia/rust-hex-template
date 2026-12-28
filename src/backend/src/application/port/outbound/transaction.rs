#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionOutcome {
    Committed,
    RolledBack,
}

pub type TransactionCallback = Box<dyn FnOnce(TransactionOutcome) + Send>;

/// Azioni da eseguire quando la transazione e' conclusa, qualunque sia l'esito.
/// Equivalente di `TransactionSynchronizationRegistry` di JTA.
pub trait TransactionSynchronizations: Send + Sync {
    fn register(&self, callback: TransactionCallback);
}
