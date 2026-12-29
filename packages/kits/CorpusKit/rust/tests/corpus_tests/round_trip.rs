// codechi:test rit
use super::*;

// MARK: - Round-trip

#[test]
fn round_trip_ingest_and_recall() {
    let _guard = shared_lock();
    let corpus = make_corpus();
    let text = "Swift is a powerful programming language developed by Apple. \
                It supports concurrency through actors and async/await semantics.";
    corpus
        .ingest(text, "doc-swift", NOW_MILLIS)
        .expect("ingest must succeed");

    let results = corpus
        .recall("programming language", 5, NOW_MILLIS)
        .expect("recall must succeed");

    assert!(!results.is_empty(), "recall must return at least one result");
    assert!(
        results.iter().all(|r| !r.chunk.text.is_empty()),
        "all results must have non-empty text"
    );
}

#[test]
fn recall_empty_corpus_returns_empty() {
    let _guard = shared_lock();
    let corpus = make_corpus();
    let results = corpus
        .recall("anything", 10, NOW_MILLIS)
        .expect("recall on empty corpus must not error");
    assert!(results.is_empty());
}

#[test]
fn recall_limit_zero_returns_empty() {
    let _guard = shared_lock();
    let corpus = make_corpus();
    corpus.ingest("hello world", "doc-1", NOW_MILLIS).unwrap();
    let results = corpus.recall("hello", 0, NOW_MILLIS).unwrap();
    assert!(results.is_empty());
}

/// SPEC I-15 and I-23; twin: CorpusTests.bm25RestartRebuildRoundTripSQLite.
#[test]
fn keyword_recall_survives_sqlite_reopen() {
    let _guard = shared_lock();
    let dir = crate::scratch::ScratchDir::new("keyword-reopen");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: dir.file("estate.sqlite"), busy_timeout_secs: 5.0 },
    );
    {
        let storage: Arc<dyn Storage> = Arc::new(persistence_kit::SqliteStorage::new(config.clone()).unwrap());
        let first = Corpus::open(storage, EmbeddingModelConfig::Deterministic).unwrap();
        first.ingest("Keyword recall must survive a process restart in CorpusKit.", "doc-restart", NOW_MILLIS).unwrap();
    }
    let storage: Arc<dyn Storage> = Arc::new(persistence_kit::SqliteStorage::new(config).unwrap());
    let second = Corpus::open(storage, EmbeddingModelConfig::Deterministic).unwrap();
    let results = second.recall("keyword recall", 5, NOW_MILLIS).unwrap();
    assert!(!results.is_empty());
    assert!(results.iter().any(|hit| hit.keyword_score.is_some()));
}

/// SPEC:768; twin: CorpusTests.encodeDrainIsStreamScoped.
#[test]
fn encode_drain_is_stream_scoped() {
    use queuekit::{Job, JobId, QueueKit, StreamId, HLC};
    use queuekit::drain_lease::DrainLease;
    use queuekit::persistencekit::PersistenceKitBackend;

    let _guard = shared_lock();
    let dir = crate::scratch::ScratchDir::new("stream-scope");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: dir.file("estate.sqlite"), busy_timeout_secs: 5.0 },
    );
    let lease = DrainLease::new(dir.path(), "encode", "stream-scope-test".into());
    assert!(lease.try_acquire(1e20));
    let storage: Arc<dyn Storage> = Arc::new(persistence_kit::SqliteStorage::new(config.clone()).unwrap());
    let corpus = Arc::new(Corpus::open(storage, EmbeddingModelConfig::Deterministic).unwrap());
    corpus.mount_ingest_queue().unwrap();
    let queue_storage = Arc::new(persistence_kit::SqliteStorage::new(config.queue_sibling("queue.sqlite").unwrap()).unwrap());
    PersistenceKitBackend::open_schema(queue_storage.as_ref()).unwrap();
    let queue = QueueKit::new(PersistenceKitBackend::new(queue_storage));
    let foreign = Job {
        id: JobId("foreign-job".into()),
        stream_id: StreamId("signal".into()),
        submitted_at: HLC { physical_time: 1, logical_count: 0, node_id: 1 },
        priority: 50,
        payload: b"foreign".to_vec(),
        extensions: Default::default(),
    };
    queue.send(&foreign).unwrap();
    corpus.enqueue_ingest("stream scoped encode content", "doc-scoped", NOW_MILLIS).unwrap();
    assert_eq!(corpus.drain_ingest_queue_once().unwrap(), 1);
    assert_eq!(corpus.drain_ingest_queue_once().unwrap(), 0);
    assert!(!corpus.recall("stream scoped encode", 5, NOW_MILLIS).unwrap().is_empty());
    let claimed = queue.drain_for_stream(&foreign.stream_id, 100, 1.0).unwrap();
    assert_eq!(claimed.len(), 1);
    assert_eq!(claimed[0].0.id, foreign.id);
    corpus.drop_ingest_queue();
    lease.release();
}
