// ingest_queue_state.rs: `IngestQueueState`, the Corpus's mounted ingest queue and its drain workers.

use super::*;

/// The Corpus-owned queue facade and drain-worker lifecycle, behind a Mutex.
/// Submission stamps come from the storage-instance clock, independent of this mount.
pub(crate) struct IngestQueueState {
    /// The QueueKit FACADE over the estate's encode queue — the shared encrypted
    /// `queue.sqlite` PersistenceKitBackend (file-backed estates) or the
    /// transient in-memory `PersistenceKitBackend` (in-memory estates), held as
    /// `Box<dyn QueueBackend>`. The Corpus drives the queue THROUGH the facade
    /// (send / drain_for_stream / reply / reply_session / await_drain) rather
    /// than reaching to the raw backend. This state is the queue's owner; the
    /// drain workers hold it weakly and upgrade it only within a pass.
    pub(super) queue: Arc<IngestQueue>,
    /// The import worker's queue facade: on SQLite estates a facade over its
    /// own connection, in-memory the same `Arc` as `queue`. Held here because
    /// the import worker holds it weakly, so this is its only owner; released
    /// with the state. Never read: it is held only to own the queue.
    pub(super) _import_queue: Arc<IngestQueue>,
    /// Stop flag for the background poll workers (encode + import). Set true at
    /// teardown; each worker checks it per pass and exits.
    pub(super) stop: Arc<AtomicBool>,
    /// The background encode worker thread handle. `take`-n and joined at teardown.
    pub(super) worker: Option<JoinHandle<()>>,
    /// The background IMPORT worker thread handle — the discrete bulk-import
    /// drainer (claims only `"import"` jobs). `take`-n and joined at teardown.
    pub(super) worker_import: Option<JoinHandle<()>>,
    /// Test observation of the workers' lease standby, so a test can wait for
    /// both workers to be standing by instead of sleeping.
    #[cfg(test)]
    pub(super) standby_trace: Arc<StandbyTrace>,
}
