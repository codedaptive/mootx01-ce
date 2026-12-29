// codechi:test rit
use super::super::*;
use crate::{
    content::CorpusContentStore, CorpusContentChange, CorpusContentConfiguration,
    CorpusDocumentStore, CorpusIndexUnitPolicy, CorpusOperatingMode, EmbeddingModelConfig,
};
use persistence_kit::Storage;
use queuekit::backend::WatchHandler;
use queuekit::{ArtifactRef, QueueError, SessionId, StreamId};
use std::any::Any;

struct FailCompleteBackend {
    inner: PersistenceKitBackend,
}

impl QueueBackend for FailCompleteBackend {
    fn write(&self, job: &Job) -> Result<(), QueueError> {
        self.inner.write(job)
    }

    fn drain_available(&self, limit: usize) -> Result<Vec<(Job, SessionId)>, QueueError> {
        self.inner.drain_available(limit)
    }

    fn complete(
        &self,
        _job_id: &JobId,
        _status: ObservationStatus,
        _artifacts: Vec<ArtifactRef>,
    ) -> Result<(), QueueError> {
        Err(QueueError::BackendUnavailable(
            "injected terminal completion failure".to_string(),
        ))
    }

    fn in_flight(&self) -> Result<Vec<Job>, QueueError> {
        self.inner.in_flight()
    }

    fn in_flight_count(&self) -> Result<usize, QueueError> {
        self.inner.in_flight_count()
    }

    fn in_flight_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        self.inner.in_flight_count_for_stream(stream)
    }

    fn completed(&self, stream: Option<&StreamId>) -> Result<Vec<Job>, QueueError> {
        self.inner.completed(stream)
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

#[test]
fn terminal_completion_error_propagates_and_leaves_reference_recoverable() {
    let storage: Arc<dyn Storage> =
        Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    crate::schema_profile::test_profile_store::migrate_standalone_profile(storage.as_ref(), false);
    let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    let record = source
        .put("completion failure remains durable", "drawer-reply", 10)
        .expect("put source");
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
    let backend: Box<dyn QueueBackend> = Box::new(FailCompleteBackend {
        inner: PersistenceKitBackend::new(queue_storage),
    });
    let queue = QueueKit::new(backend);
    let payload = ContentIndexJob::from_change(
        &CorpusContentChange::Upsert {
            id: record.id,
            revision: record.revision,
            digest: record.digest,
        },
        Some("cursor-1".to_string()),
    );
    queue
        .send(&Job {
            id: JobId("reply-failure-job".to_string()),
            stream_id: content_encode_stream_id(),
            submitted_at: queuekit::HLC {
                physical_time: 10,
                logical_count: 0,
                node_id: 1,
            },
            priority: 50,
            payload: serde_json::to_vec(&payload).expect("payload"),
            extensions: serde_json::Map::new(),
        })
        .expect("enqueue");

    let error = engine
        .drain_content_with_queue(&queue)
        .expect_err("terminal completion failure must surface");
    assert!(format!("{error:?}").contains("content reply batch"));
    assert_eq!(queue.in_flight().expect("in-flight").len(), 1);
    // The drained content stays searchable after the terminal reply failure:
    // the lexical index written by the same drain job serves the record.
    assert!(engine
        .bm25_top_k("completion failure remains durable", 5)
        .expect("bm25_top_k")
        .iter()
        .any(|(id, _)| id == "drawer-reply"));
}
