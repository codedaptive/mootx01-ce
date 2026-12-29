// mount_ingest_queue.rs: `Corpus::mount_ingest_queue`, mounting the ingest queue and starting its
// encode and import drain workers.

use super::*;
use crate::carried_claim_window::CarriedClaimWindow;

impl Corpus {
    /// Mount the corpus's dedicated ingest queue and start its foreground poll
    /// drain workers. Idempotent: re-mounting is a no-op. Takes `&Arc<Self>` so
    /// each worker can hold a `Weak<Corpus>`, upgrading to a strong `Arc` only
    /// for a drain pass.
    ///
    /// Backend selection follows the estate's durability:
    ///   - SQLite estate → the SHARED encrypted `queue.sqlite` beside the estate.
    ///     `storage.configuration().queue_sibling("queue.sqlite")` derives the
    ///     sibling config (same directory, same encryption key). A
    ///     `PersistenceKitBackend` over this sibling is the encode queue for all
    ///     streams.
    ///   - InMemory estate → a transient in-memory PersistenceKit-backed queue:
    ///     the estate itself is ephemeral, so there is nothing to persist or recover.
    pub fn mount_ingest_queue(self: &Arc<Self>) -> CorpusKitResult<()> {
        let mut guard = self
            .ingest_queue
            .lock()
            .map_err(|_| CorpusKitError::StoreUnavailable("ingest queue lock poisoned".into()))?;
        if guard.is_some() {
            return Ok(()); // idempotent
        }

        // Choose the backend by estate durability, then wrap it in the QueueKit
        // FACADE — the Corpus drives the queue through the facade, never the raw
        // backend. `Box<dyn QueueBackend>`
        // lets one facade type hold either backend.
        // Single-drainer leases: non-None only for a durable SQLite estate
        // (several processes may open it); in-memory estates are single-process.
        // One lease per stream — "encode" for the daily-driving drainer, "import"
        // for the discrete bulk-import drainer — so each stream has exactly one
        // cross-process drainer, independently.
        let mut drain_lease: Option<DrainLease> = None;
        let mut import_lease: Option<DrainLease> = None;
        // The import drainer's OWN backend connection (SQLite estates only). Both
        // drainers run multi-statement transactions; sharing one connection lets
        // worker A's BEGIN land inside worker B's open transaction ("cannot start
        // a transaction within a transaction"). A second connection to the SAME
        // queue.sqlite moves arbitration to the file level (WAL + busy_timeout) —
        // SQLite's native single-writer contract. None → the import worker shares
        // the primary facade (in-memory estates: transactions are no-ops there,
        // and a second InMemoryStorage would be a DIFFERENT queue entirely).
        let mut import_backend: Option<Box<dyn QueueBackend>> = None;
        let backend: Box<dyn QueueBackend> = match &self.storage.configuration().backend {
            BackendConfiguration::Sqlite { path, .. } => {
                // Derive the sibling config: same directory, same encryption key.
                // `queue_sibling` is deterministic — same estate → same sibling UUID
                // and path — so all processes that open the estate share one queue.sqlite.
                let sibling_cfg = self
                    .storage
                    .configuration()
                    .queue_sibling("queue.sqlite")
                    .map_err(|e| {
                        CorpusKitError::StoreUnavailable(format!("queue_sibling: {e:?}"))
                    })?;

                // The estate directory: parent of the estate path. The DrainLease
                // file lands here as `encode.drain.lease`, keyed on stream="encode", so
                // a drainer for another stream on the same queue takes its own lease file.
                let estate_dir = std::path::Path::new(path)
                    .parent()
                    .map(|p| p.to_path_buf())
                    .unwrap_or_else(|| std::path::PathBuf::from("."));

                // Owner token = PID + this Corpus instance's Arc address, so a reused
                // PID cannot impersonate a prior holder.
                let owner = format!("pid-{}-{:p}", std::process::id(), Arc::as_ptr(self));
                drain_lease = Some(DrainLease::new(&estate_dir, "encode", owner.clone()));
                import_lease = Some(DrainLease::new(&estate_dir, "import", owner));

                let qs = SqliteStorage::new(sibling_cfg.clone()).map_err(|e| {
                    CorpusKitError::StoreUnavailable(format!("queue.sqlite open: {e:?}"))
                })?;
                let qs = Arc::new(qs);
                PersistenceKitBackend::open_schema(qs.as_ref()).map_err(|e| {
                    CorpusKitError::StoreUnavailable(format!("queue.sqlite open_schema: {e:?}"))
                })?;
                // Second connection to the same queue.sqlite for the import
                // drainer (see import_backend above). The tables already exist
                // on disk, but a storage instance reads and writes only the tables
                // declared on it, so this connection opens QueueKit's schema too.
                let import_qs = SqliteStorage::new(sibling_cfg).map_err(|e| {
                    CorpusKitError::StoreUnavailable(format!("queue.sqlite import open: {e:?}"))
                })?;
                PersistenceKitBackend::open_schema(&import_qs).map_err(|e| {
                    CorpusKitError::StoreUnavailable(format!(
                        "queue.sqlite import open_schema: {e:?}"
                    ))
                })?;
                import_backend = Some(Box::new(PersistenceKitBackend::new(Arc::new(import_qs))));
                Box::new(PersistenceKitBackend::new(qs))
            }
            _ => {
                // In-memory estate: transient queue, no crash recovery, no cross-process
                // lease. A fixed estate UUID keeps the engine deterministic (no UUID()).
                let storage = Arc::new(InMemoryStorage::with_estate(ingest_queue_store_id()));
                PersistenceKitBackend::open_schema(storage.as_ref()).map_err(|e| {
                    CorpusKitError::StoreUnavailable(format!("ingest queue open_schema: {e:?}"))
                })?;
                Box::new(PersistenceKitBackend::new(storage))
            }
        };
        let queue = Arc::new(QueueKit::new(backend));

        // Foreground poll worker (an OS thread, not an async task — corpus-kit
        // carries no async runtime). It holds the facade and the corpus weakly,
        // upgrading both only for a pass. Foreground priority: the encode drain
        // serves user-facing capture/import. Stopped in `drop_ingest_queue`.
        let stop = Arc::new(AtomicBool::new(false));
        let worker_queue = Arc::downgrade(&queue);
        let worker_stop = Arc::clone(&stop);
        // Weak, upgraded for one pass at a time (see
        // `CorpusContentEngine::mount_ingest_queue`): a strong handle would
        // make the corpus its own owner and keep this thread alive after the
        // host released its last `Arc`. That release runs `Drop`, which stops
        // the worker but does not guarantee it has exited: a release that
        // lands mid-pass, on the worker itself, cannot wait for it, so that
        // pass finishes first and the worker releases the queue when the pass
        // ends. Only `drop_ingest_queue` guarantees the worker's exit: it
        // awaits it before returning.
        let worker_corpus = Arc::downgrade(self);
        let worker_gate = self.claim_gate.clone();
        #[cfg(test)]
        let standby_trace = Arc::new(StandbyTrace::default());
        #[cfg(test)]
        let worker_standby_trace = Arc::clone(&standby_trace);
        // The claim window hook in force here, which only tests install, governs
        // both workers for their lives.
        let claim_window = CarriedClaimWindow::capture();
        let handle = std::thread::Builder::new()
            .name("corpus-ingest-drain".to_string())
            .spawn(move || {
                claim_window.run(|| run_ingest_drain_loop(
                    worker_corpus, worker_queue, worker_stop, drain_lease, worker_gate,
                    #[cfg(test)]
                    worker_standby_trace,
                ));
            })
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("ingest drain spawn: {e}")))?;

        // Discrete IMPORT drain worker — same durable queue, own stream ("import"),
        // own lease, own thread, and (SQLite estates) its OWN connection so its
        // transactions arbitrate with the encode worker's at the file level
        // instead of colliding on one connection. Claims only bulk-import jobs
        // and processes them via ingest_batch_import (chunk + BM25, no
        // embed/train). Daily-driving encode jobs above are untouched.
        let import_queue = match import_backend {
            Some(backend) => Arc::new(QueueKit::new(backend)),
            None => Arc::clone(&queue),
        };
        let worker_import_queue = Arc::downgrade(&import_queue);
        let import_stop = Arc::clone(&stop);
        let import_corpus = Arc::downgrade(self);
        let import_gate = self.claim_gate.clone();
        #[cfg(test)]
        let import_standby_trace = Arc::clone(&standby_trace);
        let import_claim_window = CarriedClaimWindow::capture();
        let import_handle = std::thread::Builder::new()
            .name("corpus-import-drain".to_string())
            .spawn(move || {
                import_claim_window.run(|| run_import_drain_loop(
                    import_corpus, worker_import_queue, import_stop, import_lease, import_gate,
                    #[cfg(test)]
                    import_standby_trace,
                ));
            })
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("import drain spawn: {e}")))?;

        *self.rebuild_duty.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(
            crate::bm25_rebuild_duty::BM25RebuildDuty::start(
                queue.clone(), self.claim_gate.clone(), self.inverted_index.clone(),
            ),
        );
        *guard = Some(IngestQueueState {
            queue,
            _import_queue: import_queue,
            stop,
            worker: Some(handle),
            worker_import: Some(import_handle),
            #[cfg(test)]
            standby_trace,
        });
        Ok(())
    }
}
