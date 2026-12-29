// support.rs: `BusyFixture`, `busy_fixture` and `busy_error`, the busy-store fixture this folder's tests share; over 150 lines because the fixture and its queue readers are one setup.
use super::super::*;
use crate::{
    content::CorpusContentStore, CorpusContentChange, CorpusContentConfiguration,
    CorpusDocumentStore, CorpusIndexUnitPolicy, CorpusOperatingMode, EmbeddingModelConfig,
};
use persistence_kit::Storage;

// ── Busy-store handling ────────────────────────────────────────────────

/// The error a busy SQLite store surfaces through the storage boundary:
/// the Debug form of the rusqlite failure, flattened into text.
pub(super) fn busy_error() -> CorpusKitError {
    CorpusKitError::StoreUnavailable(
        "SqliteFailure(Error { code: DatabaseBusy, extended_code: 5 }, \
         Some(\"database is locked\"))"
            .to_string(),
    )
}

/// One in-memory engine, an unmounted in-memory queue, and one record the
/// queue holds an upsert reference for.
pub(super) struct BusyFixture {
    pub(super) engine: Arc<CorpusContentEngine>,
    pub(super) source: Arc<CorpusDocumentStore>,
    pub(super) queue: ContentQueue,
    /// The queue backend's storage, read directly for each job's persisted terminal signal.
    pub(super) queue_storage: Arc<dyn Storage>,
    pub(super) record_id: String,
    pub(super) job_id: JobId,
}

pub(super) fn busy_fixture(id: &str, text: &str) -> BusyFixture {
    let storage: Arc<dyn Storage> =
        Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    crate::schema_profile::test_profile_store::migrate_standalone_profile(storage.as_ref(), false);
    let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    let record = source.put(text, id, 10).expect("put source");
    let engine = Arc::new(
        CorpusContentEngine::open(
            Arc::clone(&storage),
            CorpusContentConfiguration::new(
                CorpusOperatingMode::Standalone,
                CorpusIndexUnitPolicy::WholeContent,
            )
            .expect("configuration"),
            Arc::clone(&source) as Arc<dyn crate::CorpusContentSource>,
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("engine"),
    );
    let queue_storage: Arc<dyn Storage> =
        Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    PersistenceKitBackend::open_schema(queue_storage.as_ref()).expect("queue schema");
    let backend: Box<dyn QueueBackend> =
        Box::new(PersistenceKitBackend::new(Arc::clone(&queue_storage)));
    let queue = QueueKit::new(backend);
    let fixture = BusyFixture {
        engine,
        source,
        queue,
        queue_storage,
        record_id: record.id.clone(),
        job_id: JobId(format!("job-{id}")),
    };
    fixture.enqueue(
        &fixture.job_id.0.clone(),
        ContentIndexJob::from_change(
            &CorpusContentChange::Upsert {
                id: record.id,
                revision: record.revision,
                digest: record.digest,
            },
            None,
        ),
        10,
    );
    fixture
}

impl BusyFixture {
    pub(super) fn enqueue(&self, job_id: &str, payload: ContentIndexJob, at: i64) {
        self.queue
            .send(&Job {
                id: JobId(job_id.to_string()),
                stream_id: content_encode_stream_id(),
                submitted_at: queuekit::HLC {
                    physical_time: at,
                    logical_count: 0,
                    node_id: 1,
                },
                priority: 50,
                payload: serde_json::to_vec(&payload).expect("payload"),
                extensions: serde_json::Map::new(),
            })
            .expect("enqueue");
    }

    pub(super) fn pending(&self) -> usize {
        self.queue
            .pending_count_for_stream(&content_encode_stream_id())
            .expect("pending")
    }

    pub(super) fn in_flight(&self) -> usize {
        self.queue.in_flight().expect("in flight").len()
    }

    pub(super) fn completed(&self) -> usize {
        self.queue
            .completed(Some(&content_encode_stream_id()))
            .expect("completed")
            .len()
    }

    /// Read each encode-stream job's persisted terminal signal, not merely the count of
    /// completed jobs: a Done reply would also retire the job but breaks the refusal contract.
    pub(super) fn terminal_statuses(&self) -> Vec<String> {
        use persistence_kit::{Column, StoragePredicate, TypedValue};

        let predicate = StoragePredicate::Eq(
            Column::new("queuekit_jobs", "stream_id"),
            TypedValue::Text(content_encode_stream_id().0),
        );
        let rows = self
            .queue_storage
            .row_store()
            .query("queuekit_jobs", Some(&predicate), &[], None, None)
            .expect("read queue terminal signals");
        let mut statuses: Vec<String> = rows
            .iter()
            .map(|row| {
                assert_eq!(row.get("status"), Some(&TypedValue::Text("done".into())));
                match row.get("signal_status") {
                    Some(TypedValue::Text(status)) => status.clone(),
                    other => panic!("job has no terminal signal: {other:?}"),
                }
            })
            .collect();
        statuses.sort();
        statuses
    }

    pub(super) fn searchable(&self) -> bool {
        self.engine
            .bm25_top_k("busy store fixture", 5)
            .expect("bm25_top_k")
            .iter()
            .any(|(id, _)| *id == self.record_id)
    }
}
