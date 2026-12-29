// mount_ingest_queue.rs: mounting the engine's ingest queue and starting its
// drain worker, with the production lease timers or given ones.

use super::*;
use crate::carried_claim_window::CarriedClaimWindow;

impl CorpusContentEngine {
    /// Mount the engine's ingest queue and start its drain worker.
    /// Idempotent. SQLite estates share the encrypted sibling queue.sqlite;
    /// in-memory estates get a transient queue.
    pub fn mount_ingest_queue(self: &Arc<Self>) -> CorpusKitResult<()> {
        self.mount_ingest_queue_with(DrainTimers::default())
    }

    pub(super) fn mount_ingest_queue_with(self: &Arc<Self>, timers: DrainTimers) -> CorpusKitResult<()> {
        let mut guard = self
            .queue_state()
            .lock()
            .map_err(|_| CorpusKitError::StoreUnavailable("content queue lock poisoned".into()))?;
        if guard.is_some() {
            return Ok(());
        }

        let mut drain_lease: Option<DrainLease> = None;
        let backend: Box<dyn QueueBackend> = match self.encode_lease_dir() {
            Some(estate_dir) => {
                let sibling_cfg = self
                    .storage_ref()
                    .configuration()
                    .queue_sibling("queue.sqlite")
                    .map_err(|e| {
                        CorpusKitError::StoreUnavailable(format!("queue_sibling: {e:?}"))
                    })?;
                let owner = format!("pid-{}-{:p}", std::process::id(), Arc::as_ptr(self));
                drain_lease = Some(DrainLease::new(&estate_dir, "encode", owner));
                let qs = SqliteStorage::new(sibling_cfg).map_err(|e| {
                    CorpusKitError::StoreUnavailable(format!("queue.sqlite open: {e:?}"))
                })?;
                let qs = Arc::new(qs);
                PersistenceKitBackend::open_schema(qs.as_ref()).map_err(|e| {
                    CorpusKitError::StoreUnavailable(format!("queue.sqlite open_schema: {e:?}"))
                })?;
                Box::new(PersistenceKitBackend::new(qs))
            }
            None => {
                let storage = Arc::new(InMemoryStorage::with_estate(content_queue_store_id()));
                PersistenceKitBackend::open_schema(storage.as_ref()).map_err(|e| {
                    CorpusKitError::StoreUnavailable(format!("content queue open_schema: {e:?}"))
                })?;
                Box::new(PersistenceKitBackend::new(storage))
            }
        };
        let queue = Arc::new(QueueKit::new(backend));
        let terminal_completions = Arc::new(ContentTerminalCompletions::default());

        let stop = Arc::new(AtomicBool::new(false));
        // The worker holds the queue weakly too: `ContentQueueState` owns it,
        // and the worker holds it strongly only within a pass (see
        // `run_content_drain_loop`).
        let worker_queue = Arc::downgrade(&queue);
        let worker_terminal_completions = Arc::clone(&terminal_completions);
        let worker_stop = Arc::clone(&stop);
        // The worker holds the engine WEAKLY and upgrades for one pass at a
        // time. A strong handle here would make the engine its own owner: a
        // host that releases its last `Arc` without calling
        // `drop_ingest_queue` would leave this thread indexing under an
        // engine nobody can reach any more (its composition policy included).
        // With the weak handle the last release runs `Drop`, which stops the
        // worker. It does not guarantee the worker has exited: a release that
        // lands mid-pass, on the worker itself, cannot wait for it, so that
        // pass finishes first and the worker releases the queue when the
        // pass ends. Only `drop_ingest_queue` guarantees the worker's exit: it
        // awaits it before returning.
        let worker_engine = Arc::downgrade(self);
        let claim_gate = self.claim_gate.clone();
        #[cfg(any(test, feature = "test-seams"))]
        let worker_lease_trace = {
            *self.lease_trace.snapshot.lock().unwrap_or_else(std::sync::PoisonError::into_inner) =
                ContentDrainLeaseObservation::default();
            Arc::clone(&self.lease_trace)
        };
        let claim_limit = CarriedClaimLimit::capture();
        let claim_window = CarriedClaimWindow::capture();
        let handle = std::thread::Builder::new()
            .name("corpus-content-drain".to_string())
            .spawn(move || {
                claim_limit.run(|| claim_window.run(|| run_content_drain_loop(
                    worker_engine, worker_queue, worker_terminal_completions,
                    worker_stop, drain_lease, claim_gate, timers,
                    #[cfg(any(test, feature = "test-seams"))]
                    worker_lease_trace,
                )));
            })
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("content drain spawn: {e}")))?;

        *self.rebuild_duty.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(
            crate::bm25_rebuild_duty::BM25RebuildDuty::start(
                queue.clone(), self.claim_gate.clone(), self.inverted_index.clone(),
            ),
        );
        *guard = Some(ContentQueueState {
            queue,
            terminal_completions,
            stop,
            worker: Some(handle),
            #[cfg(test)]
            lease_trace: Arc::clone(&self.lease_trace),
        });
        Ok(())
    }
}
