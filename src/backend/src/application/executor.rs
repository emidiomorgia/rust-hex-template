pub type Task = Box<dyn FnOnce() + Send>;

/// Esegue un task su un altro thread. Quale pool usare lo decide `config`.
pub trait Executor: Send + Sync {
    fn execute(&self, task: Task);
}
