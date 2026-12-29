// codechi:test rit
use super::super::*;
use super::terminal_commit_support::*;
use crate::{
    content::CorpusContentStore, CorpusContentChange, CorpusContentConfiguration,
    CorpusDocumentStore, CorpusIndexUnitPolicy, CorpusOperatingMode, EmbeddingModelConfig,
};
use persistence_kit::Storage;

/// `await_ingest_drain` returns only after the terminal completion has committed.
///
/// The first terminal completion is held after its `cur -> done` update and
/// before COMMIT. While the hold is active the engine's own connection reads no
/// outstanding job and an independent connection still reads it in flight. A
/// barrier with a zero no-progress window must not succeed inside the hold: it
/// reports `DrainTimeout`. After the release the post-commit barrier succeeds,
/// the independent connection reads no in-flight job, and BM25 finds the record.
#[test]
fn await_drain_waits_for_terminal_commit() {
    use persistence_kit::EstateConfiguration;

    const CEILING: Duration = Duration::from_secs(10);

    let scratch = crate::test_scratch::ScratchDir::new("await-terminal-commit");
    let queue_path = scratch.file("queue.sqlite");
    let estate_id = uuid::Uuid::new_v4();
    let queue_config = || {
        EstateConfiguration::new(
            estate_id,
            BackendConfiguration::Sqlite { path: queue_path.clone(), busy_timeout_secs: 5.0 },
        )
    };

    let (held_tx, held_rx) = std::sync::mpsc::channel();
    let (release_tx, release_rx) = std::sync::mpsc::channel::<()>();
    let gate = Arc::new(TerminalCommitGate {
        armed: AtomicBool::new(true),
        held: Mutex::new(held_tx),
        release: Mutex::new(release_rx),
    });
    let queue_storage: Arc<dyn Storage> = Arc::new(TerminalCommitStorage {
        inner: Arc::new(SqliteStorage::new(queue_config()).expect("open queue connection")),
        gate: Arc::clone(&gate),
    });
    PersistenceKitBackend::open_schema(queue_storage.as_ref()).expect("queue schema");
    // A second connection to the same file: the independent reader.
    let peer = Arc::new(PersistenceKitBackend::new(Arc::new(
        SqliteStorage::new(queue_config()).expect("open peer connection"),
    )));

    let storage: Arc<dyn Storage> =
        Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    crate::schema_profile::test_profile_store::migrate_standalone_profile(storage.as_ref(), false);
    let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    let record = source
        .put("terminal commit barrier fixture", "drawer-terminal-commit", 10)
        .expect("put source");
    let record_id = record.id.clone();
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

    let backend: Box<dyn QueueBackend> =
        Box::new(PersistenceKitBackend::new(Arc::clone(&queue_storage)));
    let queue: Arc<ContentQueue> = Arc::new(QueueKit::new(backend));
    *engine.queue_state().lock().expect("queue state lock") = Some(ContentQueueState {
        queue: Arc::clone(&queue),
        terminal_completions: Arc::new(ContentTerminalCompletions::default()),
        stop: Arc::new(AtomicBool::new(false)),
        worker: None,
        lease_trace: Arc::new(DrainLeaseTrace::default()),
    });
    queue
        .send(&Job {
            id: JobId("job-terminal-commit".to_string()),
            stream_id: content_encode_stream_id(),
            submitted_at: queuekit::HLC { physical_time: 10, logical_count: 0, node_id: 1 },
            priority: 50,
            payload: serde_json::to_vec(&ContentIndexJob::from_change(
                &CorpusContentChange::Upsert {
                    id: record.id,
                    revision: record.revision,
                    digest: record.digest,
                },
                None,
            ))
            .expect("encode reference job"),
            extensions: serde_json::Map::new(),
        })
        .expect("enqueue");

    // The drain pass runs on its own thread; its terminal completion stops at the gate.
    let (pass_tx, pass_rx) = std::sync::mpsc::channel();
    let worker_engine = Arc::clone(&engine);
    let worker_queue = Arc::clone(&queue);
    std::thread::spawn(move || {
        let pass = worker_engine
            .drain_content_with_queue(&worker_queue)
            .map(|pass| pass.claimed);
        let _ = pass_tx.send(pass);
    });
    held_rx
        .recv_timeout(CEILING)
        .expect("the terminal completion reached the commit hold");

    assert_eq!(
        engine.ingest_queue_depth().expect("same-connection depth"),
        (0, 0),
        "the engine's own connection already reads the held completion as done"
    );
    assert_eq!(
        peer.in_flight_count_for_stream(&content_encode_stream_id())
            .expect("peer in-flight count"),
        1,
        "an independent connection still reads the job as in flight during the hold"
    );

    // Zero no-progress window: a barrier that cannot see the commit must not
    // wait for it, and must not succeed either.
    let early = engine.await_ingest_drain_within(Duration::ZERO);
    let peer_at_return = peer
        .in_flight_count_for_stream(&content_encode_stream_id())
        .expect("peer in-flight count at return");
    drop(release_tx);
    let pass = pass_rx
        .recv_timeout(CEILING)
        .expect("the drain pass finishes once the commit lands");
    let after_commit = engine.await_ingest_drain();

    assert!(
        matches!(early, Err(CorpusKitError::DrainTimeout { .. })),
        "await_ingest_drain returned {early:?} before the terminal completion committed; \
         a barrier that cannot see the commit must report DrainTimeout"
    );
    assert_eq!(
        peer_at_return, 1,
        "the independent connection still read the job in flight when the barrier returned"
    );
    assert_eq!(pass.expect("drain pass"), 1, "the pass drained the one reference");
    assert_eq!(after_commit, Ok(()), "the post-commit barrier settles");
    assert!(
        peer.in_flight().expect("peer in-flight probe").is_empty(),
        "after the commit, an independent connection reads no in-flight job"
    );
    let hits = engine.bm25_top_k("terminal commit barrier", 5).expect("BM25 recall");
    assert!(
        hits.iter().any(|(id, _)| *id == record_id),
        "canonical BM25 recall finds the drained record"
    );
    engine.drop_ingest_queue();
}
