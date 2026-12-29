// Latch-error fixtures: the failing count backend and the manifest readers the latch_errors tests use.
use super::*;

/// The text of the injected pending-count fault. C3 looks for it in the latch's error.
pub(crate) const PENDING_FAULT: &str = "INJECTED_PENDING_COUNT_FAULT";

/// A QueueBackend that forwards to a real PersistenceKit backend except one
/// `pending_count_for_stream` call: the call whose 1-based index is `fail_on_call`
/// fails, every other call forwards. `pending_count` always fails (the latch never
/// calls it).
pub(crate) struct FailingCountBackend {
    pub(crate) inner: PersistenceKitBackend,
    /// The 1-based index of the `pending_count_for_stream` call that fails. The latch
    /// makes call 1 before the send and call 2 as the read-back after it.
    fail_on_call: usize,
    /// `pending_count_for_stream` calls made so far.
    pub(crate) calls: AtomicUsize,
}

impl FailingCountBackend {
    /// A backend over a fresh InMemory queue whose `fail_on_call`-th stream count fails.
    pub(crate) fn failing_on(fail_on_call: usize) -> Self {
        let queue_storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(
            EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory),
        ));
        PersistenceKitBackend::open_schema(queue_storage.as_ref()).expect("open queue schema");
        FailingCountBackend {
            inner: PersistenceKitBackend::new(queue_storage),
            fail_on_call,
            calls: AtomicUsize::new(0),
        }
    }
}

impl QueueBackend for FailingCountBackend {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn write(&self, job: &Job) -> Result<(), QueueError> {
        self.inner.write(job)
    }
    fn drain_available(&self, limit: usize) -> Result<Vec<(Job, SessionId)>, QueueError> {
        self.inner.drain_available(limit)
    }
    fn drain_available_for_stream(
        &self,
        stream: &StreamId,
        limit: usize,
    ) -> Result<Vec<(Job, SessionId)>, QueueError> {
        self.inner.drain_available_for_stream(stream, limit)
    }
    fn pending_count(&self) -> Result<usize, QueueError> {
        Err(QueueError::BackendUnavailable(PENDING_FAULT.into()))
    }
    fn pending_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        let call = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
        if call == self.fail_on_call {
            return Err(QueueError::BackendUnavailable(PENDING_FAULT.into()));
        }
        self.inner.pending_count_for_stream(stream)
    }
    fn watch(&self, handler: WatchHandler) -> Result<(), QueueError> {
        self.inner.watch(handler)
    }
    fn complete(
        &self,
        job_id: &JobId,
        status: ObservationStatus,
        artifacts: Vec<ArtifactRef>,
    ) -> Result<(), QueueError> {
        self.inner.complete(job_id, status, artifacts)
    }
    fn in_flight(&self) -> Result<Vec<Job>, QueueError> {
        self.inner.in_flight()
    }
    fn completed(&self, stream_id: Option<&StreamId>) -> Result<Vec<Job>, QueueError> {
        self.inner.completed(stream_id)
    }
}

/// The estate manifest the latch reads and writes. The caller owns this table (LocusKit
/// in production); the latch test declares a minimal one, as `reindex_latch_tests.rs` does.
pub(crate) fn manifest_storage() -> Arc<dyn Storage> {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::InMemory,
    )));
    storage
        .open(&SchemaDeclaration::new(
            "DeclaredReadsLatchManifest",
            1,
            vec![TableDeclaration::new(
                "manifest",
                vec![ColumnDeclaration::text("key"), ColumnDeclaration::text("value")],
                vec!["key".to_string()],
            )],
        ))
        .expect("open manifest schema");
    storage
}

/// The manifest rows carrying the reindex flag key.
pub(crate) fn reindex_flag_rows(storage: &Arc<dyn Storage>) -> Vec<StorageRow> {
    storage
        .row_store()
        .query(
            "manifest",
            Some(&StoragePredicate::Eq(
                Column::new("manifest", "key"),
                TypedValue::Text(REINDEX_MANIFEST_KEY.to_string()),
            )),
            &[],
            None,
            None,
        )
        .expect("read manifest")
}
