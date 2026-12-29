// codechi:test rit
use super::super::*;
use super::terminal_commit_support::*;
use crate::{
    content::CorpusContentStore, CorpusContentChange, CorpusContentConfiguration,
    CorpusDocumentStore, CorpusIndexUnitPolicy, CorpusOperatingMode, EmbeddingModelConfig,
};
use persistence_kit::Storage;

/// Each committed terminal completion re-arms the drain window. A zero-window
/// barrier waits through three real terminal commits: every attempt commits one,
/// reports its deadline timeout, and the next attempt continues. The last commit
/// runs inside an armed transaction hold, so success cannot be reported before
/// that commit lands. The barrier and the per-attempt commits are the real engine
/// waiter and real SQLite commits; the attempt script only sequences them.
#[test]
fn terminal_commits_rearm_drain_window() {
    use persistence_kit::EstateConfiguration;

    const JOBS: usize = 3;
    const CEILING: Duration = Duration::from_secs(10);

    let scratch = crate::test_scratch::ScratchDir::new("terminal-commits-rearm");
    let queue_path = scratch.file("queue.sqlite");
    let estate_id = uuid::Uuid::new_v4();
    let queue_config = || {
        EstateConfiguration::new(
            estate_id,
            BackendConfiguration::Sqlite { path: queue_path.clone(), busy_timeout_secs: 5.0 },
        )
    };

    let (signal_tx, signal_rx) = std::sync::mpsc::channel::<()>();
    let (release_tx, release_rx) = std::sync::mpsc::channel::<()>();
    let final_gate = Arc::new(TerminalCommitGate {
        armed: AtomicBool::new(false),
        held: Mutex::new(signal_tx.clone()),
        release: Mutex::new(release_rx),
    });
    let queue_storage: Arc<dyn Storage> = Arc::new(TerminalCommitStorage {
        inner: Arc::new(SqliteStorage::new(queue_config()).expect("open queue connection")),
        gate: Arc::clone(&final_gate),
    });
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

    let pending_terminals = Arc::new(Mutex::new(std::collections::VecDeque::new()));
    let terminal_commits = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let fail_replies = Arc::new(AtomicBool::new(true));
    let backend: Box<dyn QueueBackend> = Box::new(TerminalAttemptBackend {
        inner: PersistenceKitBackend::new(Arc::clone(&queue_storage)),
        pending_terminals: Arc::clone(&pending_terminals),
        terminal_commits: Arc::clone(&terminal_commits),
        fail_replies: Arc::clone(&fail_replies),
        final_gate: Arc::clone(&final_gate),
    });
    let queue: Arc<ContentQueue> = Arc::new(QueueKit::new(backend));
    *engine.queue_state().lock().expect("queue state lock") = Some(ContentQueueState {
        queue: Arc::clone(&queue),
        terminal_completions: Arc::new(ContentTerminalCompletions::default()),
        stop: Arc::new(AtomicBool::new(false)),
        worker: None,
        lease_trace: Arc::new(DrainLeaseTrace::default()),
    });

    let mut record_ids = Vec::new();
    for n in 0..JOBS {
        let record = source
            .put(&format!("terminal rearm fixture {n}"), &format!("drawer-rearm-{n}"), 10)
            .expect("put source");
        let job_id = JobId(format!("job-rearm-{n}"));
        queue
            .send(&Job {
                id: job_id.clone(),
                stream_id: content_encode_stream_id(),
                submitted_at: queuekit::HLC {
                    physical_time: 10 + n as i64,
                    logical_count: 0,
                    node_id: 1,
                },
                priority: 50,
                payload: serde_json::to_vec(&ContentIndexJob::from_change(
                    &CorpusContentChange::Upsert {
                        id: record.id.clone(),
                        revision: record.revision,
                        digest: record.digest,
                    },
                    None,
                ))
                .expect("encode reference job"),
                extensions: serde_json::Map::new(),
            })
            .expect("enqueue");
        pending_terminals.lock().expect("terminal script").push_back(job_id);
        record_ids.push(record.id);
    }

    // Staging: the claim and index writes commit, then the reply fails, so every
    // job stays in flight with its content already indexed. Replies resume after.
    let staged = engine.drain_content_with_queue(&queue);
    assert!(staged.is_err(), "the staging pass's reply fails, leaving every job in flight");
    fail_replies.store(false, Ordering::SeqCst);
    assert_eq!(
        peer.in_flight_count_for_stream(&content_encode_stream_id())
            .expect("peer in-flight count"),
        JOBS,
        "every staged job is in flight on the independent connection"
    );

    let outcome = Arc::new(Mutex::new(None::<(CorpusKitResult<()>, usize)>));
    let waiter_engine = Arc::clone(&engine);
    let waiter_peer = Arc::clone(&peer);
    let waiter_outcome = Arc::clone(&outcome);
    let waiter = std::thread::spawn(move || {
        let result = waiter_engine.await_ingest_drain_within(Duration::ZERO);
        let peer_at_return = waiter_peer
            .in_flight_count_for_stream(&content_encode_stream_id())
            .expect("peer in-flight count at return");
        *waiter_outcome.lock().expect("outcome slot") = Some((result, peer_at_return));
        let _ = signal_tx.send(());
    });

    // Two possible first signals: the final commit reached its hold (the waiter
    // is still inside the barrier, so no outcome is recorded yet), or the waiter
    // finished. Only the hold case probes state and releases the gate.
    let first_signal = signal_rx.recv_timeout(CEILING).is_ok();
    let mut hold_probe = None;
    if first_signal && outcome.lock().expect("outcome slot").is_none() {
        hold_probe = Some((
            engine.ingest_queue_depth(),
            peer.in_flight_count_for_stream(&content_encode_stream_id()),
        ));
        let _ = release_tx.send(());
        let _ = signal_rx.recv_timeout(CEILING);
    }
    let finished = outcome.lock().expect("outcome slot").is_some();
    if finished {
        waiter.join().expect("waiter thread");
    }
    drop(release_tx);
    let (result, peer_at_return) = outcome
        .lock()
        .expect("outcome slot")
        .take()
        .expect("the barrier reported an outcome");

    if let Some((depth, peer_while_held)) = hold_probe {
        assert_eq!(
            depth.expect("same-connection depth"),
            (0, 0),
            "while the final commit is held, the engine's own connection reads it as done"
        );
        assert_eq!(
            peer_while_held.expect("peer in-flight count"),
            1,
            "while the final commit is held, the independent connection still reads it in flight"
        );
    }
    assert_eq!(
        result,
        Ok(()),
        "the zero-window barrier gave up after {} of {} terminal commits; each committed \
         terminal completion must re-arm the drain window",
        terminal_commits.load(Ordering::SeqCst),
        JOBS
    );
    assert_eq!(
        terminal_commits.load(Ordering::SeqCst),
        JOBS,
        "every staged job committed through a barrier attempt"
    );
    assert_eq!(peer_at_return, 0, "success was reported only after the last commit");
    assert!(
        peer.in_flight().expect("peer in-flight probe").is_empty(),
        "after the barrier, no staged job is in flight"
    );
    let hits = engine.bm25_top_k("terminal rearm fixture", 10).expect("BM25 recall");
    for record_id in &record_ids {
        assert!(
            hits.iter().any(|(hit, _)| hit == record_id),
            "canonical BM25 recall finds {record_id}"
        );
    }
    engine.drop_ingest_queue();
}
