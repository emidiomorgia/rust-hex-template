use rayon::{ThreadPool, ThreadPoolBuilder};

use crate::application::executor::{Executor, Task};
use crate::domain::exception::BoxError;

/// Pool fisso di thread dedicati, con nome `<prefix>N`.
///
/// Se ne creano due: `db-worker-`, con tanti thread quante le connessioni (I/O bound), e `cpu-worker-`, uno
/// per core: piu' thread dei core non renderebbero il calcolo piu' veloce.
pub struct FixedThreadPool(ThreadPool);

impl FixedThreadPool {
    /// `threads` pari a 0: uno per core.
    pub fn new(prefix: &'static str, threads: usize) -> Result<Self, BoxError> {
        let pool = ThreadPoolBuilder::new()
            .num_threads(threads)
            .thread_name(move |index| format!("{prefix}{}", index + 1))
            // Senza gestore un panic terminerebbe il processo
            .panic_handler(|_| tracing::error!("Task terminato con un panic"))
            .build()?;
        Ok(Self(pool))
    }
}

impl Executor for FixedThreadPool {
    fn execute(&self, task: Task) {
        self.0.spawn(task);
    }
}
