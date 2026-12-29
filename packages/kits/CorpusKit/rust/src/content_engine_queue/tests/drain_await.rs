// codechi:test rit
use super::super::*;
use super::support::*;
use crate::{
    content::CorpusContentStore, CorpusContentChange, CorpusContentConfiguration,
    CorpusDocumentStore, CorpusIndexUnitPolicy, CorpusOperatingMode, EmbeddingModelConfig,
};
use persistence_kit::Storage;
use queuekit::backend::WatchHandler;
use queuekit::{ArtifactRef, QueueError, SessionId, StreamId};
use std::any::Any;
use crate::CorpusContentSource as _;

#[test]
fn progressing_batch_settles() {
    use std::sync::{atomic::AtomicUsize, Weak};

    struct ProgressingBatchBackend {
        inner: PersistenceKitBackend,
        engine: Weak<CorpusContentEngine>,
        polls: AtomicUsize,
        completed_passes: AtomicUsize,
    }

    impl QueueBackend for ProgressingBatchBackend {
        fn write(&self, job: &Job) -> Result<(), QueueError> {
            self.inner.write(job)
        }

        fn write_batch(&self, jobs: &[Job]) -> Result<usize, QueueError> {
            self.inner.write_batch(jobs)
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

        fn complete_batch(
            &self,
            completions: &[(JobId, ObservationStatus)],
        ) -> Result<usize, QueueError> {
            self.inner.complete_batch(completions)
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
            self.inner.drain_available_for_stream(stream, limit.min(4))
        }

        fn pending_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
            self.inner.pending_count_for_stream(stream)
        }

        fn outstanding_count(&self) -> Result<usize, QueueError> {
            self.inner.outstanding_count()
        }

        fn outstanding_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
            self.inner.outstanding_count_for_stream(stream)
        }

        fn await_drain(
            &self,
            poll_interval: Duration,
            timeout: Duration,
        ) -> Result<(), QueueError> {
            self.inner.await_drain(poll_interval, timeout)
        }

        fn await_drain_for_stream(
            &self,
            stream: &StreamId,
            _poll_interval: Duration,
            timeout: Duration,
        ) -> Result<(), QueueError> {
            let outstanding = self.inner.outstanding_count_for_stream(stream)?;
            self.polls.fetch_add(1, Ordering::SeqCst);
            assert_eq!(timeout, Duration::ZERO, "one poll per wait attempt");
            if outstanding == 0 {
                return Ok(());
            }
            let pending = self.inner.pending_count_for_stream(stream)?;
            let in_flight = self.inner.in_flight_count_for_stream(stream)?;
            let engine = self.engine.upgrade().expect("live engine");
            let progress_before = engine.drain_progress.load(Ordering::Acquire);
            // The facade holds no queue lock here. Complete one real pass
            // after the poll snapshot but before returning its timeout.
            let completed = engine.drain_content_queue_once().expect("drain one real pass");
            assert!(completed > 0, "each nonempty poll completes work");
            assert!(engine.has_drain_progress_since(progress_before));
            assert_eq!(
                self.inner.outstanding_count_for_stream(stream)?,
                outstanding - completed,
            );
            self.completed_passes.fetch_add(1, Ordering::SeqCst);
            // Model a deadline poll whose reply predates those completions.
            Err(QueueError::DrainTimeout { pending, in_flight })
        }

        fn watch(&self, handler: WatchHandler) -> Result<(), QueueError> {
            self.inner.watch(handler)
        }

        fn as_any(&self) -> &dyn Any {
            self
        }
    }

    let storage: Arc<dyn Storage> =
        Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    crate::schema_profile::test_profile_store::migrate_standalone_profile(storage.as_ref(), false);
    let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    let engine = Arc::new(CorpusContentEngine::open(
        storage,
        CorpusContentConfiguration::new(
            CorpusOperatingMode::Standalone,
            CorpusIndexUnitPolicy::WholeContent,
        ).expect("configuration"),
        Arc::clone(&source) as Arc<dyn crate::CorpusContentSource>,
        vec![EmbeddingModelConfig::Deterministic],
    ).expect("engine"));
    let queue_storage: Arc<dyn Storage> =
        Arc::new(InMemoryStorage::with_estate(content_queue_store_id()));
    PersistenceKitBackend::open_schema(queue_storage.as_ref()).expect("queue schema");
    let backend: Box<dyn QueueBackend> = Box::new(ProgressingBatchBackend {
        inner: PersistenceKitBackend::new(queue_storage),
        engine: Arc::downgrade(&engine),
        polls: AtomicUsize::new(0),
        completed_passes: AtomicUsize::new(0),
    });
    let queue = Arc::new(QueueKit::new(backend));
    *engine.queue_state().lock().expect("queue state") = Some(ContentQueueState {
        queue: Arc::clone(&queue),
        terminal_completions: Arc::new(ContentTerminalCompletions::default()),
        stop: Arc::new(AtomicBool::new(false)),
        worker: None,
        lease_trace: Arc::new(DrainLeaseTrace::default()),
    });

    let mut items = Vec::new();
    let mut ids = Vec::new();
    for index in 0..12 {
        let id = format!("drawer-progress-{index}");
        let record = source.put("busy store fixture text", &id, 10).expect("put");
        ids.push(id);
        items.push((ContentIndexJob::from_change(
            &CorpusContentChange::Upsert {
                id: record.id,
                revision: record.revision,
                digest: record.digest,
            },
            None,
        ), 10));
    }
    engine.enqueue_change_batch(&items).expect("enqueue one batch");
    assert_eq!(engine.ingest_queue_depth().expect("pending batch"), (12, 0));

    let result = engine.await_ingest_drain_within(Duration::ZERO);
    assert_eq!(result, Ok(()), "job completions must re-arm the wait");
    assert_eq!(engine.ingest_queue_depth().expect("drained batch"), (0, 0));
    let script = queue.backend().as_any().downcast_ref::<ProgressingBatchBackend>()
        .expect("scripted backend");
    let re_arms = script.polls.load(Ordering::SeqCst) - 1;
    let completed_passes = script.completed_passes.load(Ordering::SeqCst);
    assert_eq!(re_arms, completed_passes, "each work pass re-arms the wait");
    assert!(re_arms >= 2, "the barrier must re-arm repeatedly");
    assert_eq!(completed_passes, 3, "twelve jobs drain in three four-job passes");
    assert_eq!(queue.completed(Some(&content_encode_stream_id())).expect("completed jobs").len(), 12);
    let hits = engine.bm25_top_k("busy store fixture", 20).expect("search");
    for id in ids {
        assert!(hits.iter().any(|(hit, _)| hit == &id), "missing {id}");
    }
}

#[test]
fn stalled_job_times_out() {
    let f = busy_fixture("drawer-stalled", "busy store fixture text");
    let (entered_tx, entered_rx) = std::sync::mpsc::channel();
    let (release_tx, release_rx) = std::sync::mpsc::channel();
    let release_rx = std::sync::Mutex::new(release_rx);
    f.engine.arm_ingest_failure_hook(Some(Box::new(move |_id: &str| {
        entered_tx.send(()).expect("notify blocked job");
        release_rx.lock().expect("latch lock").recv().expect("release job");
        Ok(())
    })));
    let record = f.source.record(&f.record_id).expect("record").expect("live");
    f.engine.enqueue_change_batch(&[(ContentIndexJob::from_change(
        &CorpusContentChange::Upsert {
            id: record.id,
            revision: record.revision,
            digest: record.digest,
        },
        None,
    ), 10)]).expect("enqueue blocked job");
    entered_rx.recv_timeout(Duration::from_secs(10)).expect("worker blocked");
    // A broken timeout must still return once this independent release fires.
    let safety_release_tx = release_tx.clone();
    let safety_release = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(3));
        let _ = safety_release_tx.send(());
    });
    let result = f.engine.await_ingest_drain_within(Duration::from_millis(200));
    let _ = release_tx.send(());
    let cleanup = f.engine.await_ingest_drain();
    f.engine.drop_ingest_queue();
    safety_release.join().expect("safety release thread");
    assert_eq!(result, Err(CorpusKitError::DrainTimeout { pending: 0, in_flight: 1 }));
    cleanup.expect("released drain settles");
    assert!(f.searchable());
}

#[test]
fn maps_timeout_depths() {
    let timeout = crate::content_engine_queue::drain_await_error(
        queuekit::QueueError::DrainTimeout { pending: 3, in_flight: 4 },
        "content drain await",
    );
    assert_eq!(timeout, CorpusKitError::DrainTimeout { pending: 3, in_flight: 4 });
    assert!(!timeout.is_store_busy());
}

#[test]
fn preserves_other_error() {
    let other = crate::content_engine_queue::drain_await_error(
        queuekit::QueueError::BackendUnavailable("offline".into()),
        "legacy drain await",
    );
    assert!(matches!(other, CorpusKitError::StoreUnavailable(ref message)
        if message.contains("legacy drain await") && message.contains("offline")));
}
