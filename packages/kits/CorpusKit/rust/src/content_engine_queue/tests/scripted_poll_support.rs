// scripted_poll_support.rs: `ScriptedPollBackend` and `sqlite_queue_fixture`, shared fixtures for the scripted barrier-poll seam; over 150 lines because the backend's trait impl is one fake.
use super::super::*;
use crate::{
    CorpusContentConfiguration, CorpusDocumentStore, CorpusIndexUnitPolicy, CorpusOperatingMode,
    EmbeddingModelConfig,
};
use persistence_kit::Storage;
use queuekit::backend::WatchHandler;
use queuekit::{ArtifactRef, QueueError, SessionId, StreamId};
use std::any::Any;

/// Work a scripted barrier poll runs before it reports its timeout.
pub(super) type PollScript = Box<dyn Fn(usize, &PersistenceKitBackend) + Send + Sync>;

/// Queue backend whose barrier poll runs a script and then reports a deadline
/// timeout, as an attempt does when nothing has committed inside its window.
/// `attempts` counts polls, `busy_claims` counts claims refused as busy, and
/// `fail_claims` and `fail_replies` inject those failures on the real backend.
pub(super) struct ScriptedPollBackend {
    pub(super) inner: PersistenceKitBackend,
    pub(super) attempts: Arc<std::sync::atomic::AtomicUsize>,
    pub(super) busy_claims: Arc<std::sync::atomic::AtomicUsize>,
    pub(super) fail_claims: Arc<AtomicBool>,
    pub(super) fail_replies: Arc<AtomicBool>,
    pub(super) script: PollScript,
}

impl QueueBackend for ScriptedPollBackend {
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
        if self.fail_replies.load(Ordering::SeqCst) {
            return Err(QueueError::BackendUnavailable("injected reply failure".to_string()));
        }
        self.inner.complete(job_id, status, artifacts)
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

    fn pending_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        self.inner.pending_count_for_stream(stream)
    }

    fn drain_available_for_stream(
        &self,
        stream: &StreamId,
        limit: usize,
    ) -> Result<Vec<(Job, SessionId)>, QueueError> {
        if self.fail_claims.load(Ordering::SeqCst) {
            self.busy_claims.fetch_add(1, Ordering::SeqCst);
            return Err(QueueError::BackendUnavailable(
                "SqliteFailure(Error { code: DatabaseBusy, extended_code: 5 }, \
                 Some(\"database is locked\"))"
                    .to_string(),
            ));
        }
        self.inner.drain_available_for_stream(stream, limit)
    }

    fn outstanding_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        self.inner.outstanding_count_for_stream(stream)
    }

    fn await_drain_for_stream(
        &self,
        stream: &StreamId,
        _poll_interval: Duration,
        _timeout: Duration,
    ) -> Result<(), QueueError> {
        let attempt = self.attempts.fetch_add(1, Ordering::SeqCst) + 1;
        (self.script)(attempt, &self.inner);
        Err(QueueError::DrainTimeout {
            pending: self.inner.pending_count_for_stream(stream)?,
            in_flight: self.inner.in_flight_count_for_stream(stream)?,
        })
    }

    fn watch(&self, handler: WatchHandler) -> Result<(), QueueError> {
        self.inner.watch(handler)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Writer storage over a fresh SQLite queue file, an independent peer connection
/// to that file, and an in-memory content engine over a document store.
pub(super) fn sqlite_queue_fixture(
    scratch: &crate::test_scratch::ScratchDir,
) -> (
    Arc<dyn Storage>,
    Arc<PersistenceKitBackend>,
    Arc<CorpusContentEngine>,
    Arc<CorpusDocumentStore>,
) {
    use persistence_kit::EstateConfiguration;

    let path = scratch.file("queue.sqlite");
    let estate_id = uuid::Uuid::new_v4();
    let queue_config = || {
        EstateConfiguration::new(
            estate_id,
            BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: 5.0 },
        )
    };
    let queue_storage: Arc<dyn Storage> =
        Arc::new(SqliteStorage::new(queue_config()).expect("open queue connection"));
    PersistenceKitBackend::open_schema(queue_storage.as_ref()).expect("queue schema");
    let peer = Arc::new(PersistenceKitBackend::new(Arc::new(
        SqliteStorage::new(queue_config()).expect("open peer connection"),
    )));

    let storage: Arc<dyn Storage> =
        Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    crate::schema_profile::test_profile_store::migrate_standalone_profile(storage.as_ref(), false);
    let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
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
    (queue_storage, peer, engine, source)
}
