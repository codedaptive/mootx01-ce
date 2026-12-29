// brain/scheduler/schedule/queue_open_step.rs — the SQLite signals-queue
// setup step named by `SchedulerError::QueueOpenFailed`.

/// The setup step that prevented a SQLite signals queue from opening.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueueOpenStep {
    /// Deriving the SQLite estate's queue sibling configuration.
    QueueSibling,
    /// Opening the queue sibling with `SqliteStorage::new`.
    SqliteStorageNew,
    /// Initializing the queue tables with `PersistenceKitBackend::open_schema`.
    OpenSchema,
}
