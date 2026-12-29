// codechi:test rit
use super::super::*;
use super::scripted_poll_support::*;
use crate::{content::CorpusContentStore, CorpusContentChange};

/// Progress made before a busy claim must not re-arm an expiring wait. The poll
/// runs real indexing work whose reply fails with a non-busy error (its ticks
/// are progress and every claimed job stays in flight), then the next claim
/// meets a busy store. The busy refusal invalidates the earlier ticks, so the
/// wait ends after that one poll.
#[test]
fn busy_claim_invalidates_earlier_progress() {
    const JOBS: usize = 3;

    let scratch = crate::test_scratch::ScratchDir::new("busy-claim-invalidates");
    let (queue_storage, peer, engine, source) = sqlite_queue_fixture(&scratch);
    let attempts = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let busy_claims = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let fail_claims = Arc::new(AtomicBool::new(false));
    let fail_replies = Arc::new(AtomicBool::new(true));

    let weak_engine = Arc::downgrade(&engine);
    let script_fail_claims = Arc::clone(&fail_claims);
    let script: PollScript = Box::new(move |attempt: usize, _inner: &PersistenceKitBackend| {
        if attempt != 1 {
            return;
        }
        let Some(engine) = weak_engine.upgrade() else {
            return;
        };
        // Real indexing work: claims all jobs, prepares them (progress ticks), and
        // then fails the reply with a non-busy error, so every job stays in flight.
        let _ = engine.drain_content_queue_once();
        script_fail_claims.store(true, Ordering::SeqCst);
        // The next claim is refused as busy, after the work above.
        let _ = engine.drain_content_queue_once();
    });

    let backend: Box<dyn QueueBackend> = Box::new(ScriptedPollBackend {
        inner: PersistenceKitBackend::new(Arc::clone(&queue_storage)),
        attempts: Arc::clone(&attempts),
        busy_claims: Arc::clone(&busy_claims),
        fail_claims,
        fail_replies,
        script,
    });
    let queue: Arc<ContentQueue> = Arc::new(QueueKit::new(backend));
    *engine.queue_state().lock().expect("queue state lock") = Some(ContentQueueState {
        queue: Arc::clone(&queue),
        terminal_completions: Arc::new(ContentTerminalCompletions::default()),
        stop: Arc::new(AtomicBool::new(false)),
        worker: None,
        lease_trace: Arc::new(DrainLeaseTrace::default()),
    });

    for n in 0..JOBS {
        let record = source
            .put(&format!("busy claim fixture {n}"), &format!("drawer-busy-claim-{n}"), 10)
            .expect("put source");
        queue
            .send(&Job {
                id: JobId(format!("job-busy-claim-{n}")),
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
    }

    let progress_before = engine.drain_progress.load(Ordering::Acquire);
    let result = engine.await_ingest_drain_within(Duration::ZERO);
    let progress_after = engine.drain_progress.load(Ordering::Acquire);
    let peer_in_flight = peer
        .in_flight_count_for_stream(&content_encode_stream_id())
        .expect("peer in-flight count");
    let peer_pending = peer
        .pending_count_for_stream(&content_encode_stream_id())
        .expect("peer pending count");

    assert!(progress_after > progress_before, "the poll's real work ticked progress before the busy claim");
    assert_eq!(busy_claims.load(Ordering::SeqCst), 1, "the second claim met the injected busy store");
    assert_eq!(
        (peer_pending, peer_in_flight),
        (0, JOBS),
        "the failed reply and the refused claim leave every job in flight, frontier unchanged"
    );
    assert!(
        matches!(result, Err(CorpusKitError::DrainTimeout { .. })),
        "a wait whose only progress preceded a busy claim times out, got {result:?}"
    );
    assert_eq!(
        attempts.load(Ordering::SeqCst),
        1,
        "a busy claim invalidates progress made before it: the wait must not re-arm on it"
    );
    engine.drop_ingest_queue();
}
