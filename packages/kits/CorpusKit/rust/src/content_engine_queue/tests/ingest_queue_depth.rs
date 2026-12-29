// codechi:test rit
use super::super::*;
use crate::{
    CorpusContentConfiguration, CorpusDocumentStore, CorpusIndexUnitPolicy, CorpusOperatingMode,
    EmbeddingModelConfig,
};
use persistence_kit::Storage;
use queuekit::backend::WatchHandler;
use queuekit::{ArtifactRef, QueueError, SessionId, StreamId};
use std::any::Any;

/// Forwards to a real backend and counts the calls that list job rows
/// (`in_flight`, `completed`). Every other call, including the aggregate
/// counts, passes straight through.
struct RowListingSpyBackend {
    inner: PersistenceKitBackend,
    listing_calls: Arc<std::sync::atomic::AtomicUsize>,
}

impl QueueBackend for RowListingSpyBackend {
    fn write(&self, job: &Job) -> Result<(), QueueError> {
        self.inner.write(job)
    }

    fn drain_available(&self, limit: usize) -> Result<Vec<(Job, SessionId)>, QueueError> {
        self.inner.drain_available(limit)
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
        self.listing_calls.fetch_add(1, Ordering::SeqCst);
        self.inner.in_flight()
    }

    fn completed(&self, stream: Option<&StreamId>) -> Result<Vec<Job>, QueueError> {
        self.listing_calls.fetch_add(1, Ordering::SeqCst);
        self.inner.completed(stream)
    }

    fn in_flight_count(&self) -> Result<usize, QueueError> {
        self.inner.in_flight_count()
    }

    fn in_flight_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        self.inner.in_flight_count_for_stream(stream)
    }

    fn pending_count(&self) -> Result<usize, QueueError> {
        self.inner.pending_count()
    }

    fn drain_available_for_stream(
        &self,
        stream: &StreamId,
        limit: usize,
    ) -> Result<Vec<(Job, SessionId)>, QueueError> {
        self.inner.drain_available_for_stream(stream, limit)
    }

    fn pending_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        self.inner.pending_count_for_stream(stream)
    }

    fn watch(&self, handler: WatchHandler) -> Result<(), QueueError> {
        self.inner.watch(handler)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// `ingest_queue_depth` is polled in a loop by the reindex backfill's
/// backpressure wait; it must answer from aggregate counts and never list
/// (and decode) the in-flight job rows.
#[test]
fn ingest_queue_depth_reads_no_job_rows() {
    let storage: Arc<dyn Storage> =
        Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    crate::schema_profile::test_profile_store::migrate_standalone_profile(storage.as_ref(), false);
    let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    let engine = CorpusContentEngine::open(
        Arc::clone(&storage),
        CorpusContentConfiguration::new(
            CorpusOperatingMode::Standalone,
            CorpusIndexUnitPolicy::WholeContent,
        )
        .expect("configuration"),
        Arc::clone(&source) as Arc<dyn crate::CorpusContentSource>,
        vec![EmbeddingModelConfig::Deterministic],
    )
    .expect("engine");

    let queue_storage: Arc<dyn Storage> =
        Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    PersistenceKitBackend::open_schema(queue_storage.as_ref()).expect("queue schema");
    let listing_calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let backend: Box<dyn QueueBackend> = Box::new(RowListingSpyBackend {
        inner: PersistenceKitBackend::new(queue_storage),
        listing_calls: Arc::clone(&listing_calls),
    });
    let queue = Arc::new(QueueKit::new(backend));
    *engine.queue_state().lock().expect("queue state lock") = Some(ContentQueueState {
        queue: Arc::clone(&queue),
        terminal_completions: Arc::new(ContentTerminalCompletions::default()),
        stop: Arc::new(AtomicBool::new(false)),
        worker: None,
        lease_trace: Arc::new(DrainLeaseTrace::default()),
    });

    let job = |seq: i64, stream: StreamId| Job {
        id: JobId(format!("depth-{seq:04}")),
        stream_id: stream,
        submitted_at: queuekit::HLC {
            physical_time: seq,
            logical_count: 0,
            node_id: 1,
        },
        priority: 50,
        payload: Vec::new(),
        extensions: serde_json::Map::new(),
    };
    // Encode: 3 claimed, 2 pending. Import: 2 claimed (must not inflate the
    // encode probe).
    let import = StreamId("import".to_string());
    for seq in 1..=3 {
        queue.send(&job(seq, content_encode_stream_id())).expect("send");
    }
    for seq in 4..=5 {
        queue.send(&job(seq, import.clone())).expect("send");
    }
    assert_eq!(queue.backend().drain_available(100_000).expect("claim").len(), 5);
    for seq in 6..=7 {
        queue.send(&job(seq, content_encode_stream_id())).expect("send");
    }

    let (pending, in_flight) = engine.ingest_queue_depth().expect("depth");
    assert_eq!((pending, in_flight), (2, 3));
    assert_eq!(
        listing_calls.load(Ordering::SeqCst),
        0,
        "the depth probe must not list job rows"
    );
}
