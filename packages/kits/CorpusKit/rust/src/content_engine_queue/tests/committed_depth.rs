// codechi:test rit
use super::super::*;
use super::scripted_poll_support::*;
use crate::{content::CorpusContentStore, CorpusContentChange};

/// Replacement writes precede terminal completions, so committed depth alternates
/// between JOBS + 1 and JOBS, never below its starting value. The zero-window barrier
/// must not re-arm: its one scripted poll produces neither a new low nor work ticks.
#[test]
fn terminal_completions_at_constant_depth_do_not_rearm() {
    const JOBS: usize = 3;

    let scratch = crate::test_scratch::ScratchDir::new("constant-depth-no-rearm");
    let (queue_storage, peer, engine, _source) = sqlite_queue_fixture(&scratch);
    let attempts = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let terminal_commits = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let min_depth = Arc::new(std::sync::atomic::AtomicUsize::new(usize::MAX));
    let claimed = Arc::new(Mutex::new(std::collections::VecDeque::<JobId>::new()));

    let script_claimed = Arc::clone(&claimed);
    let script_commits = Arc::clone(&terminal_commits);
    let script_min = Arc::clone(&min_depth);
    let script_peer = Arc::clone(&peer);
    let script: PollScript = Box::new(move |attempt: usize, inner: &PersistenceKitBackend| {
        if attempt != 1 {
            return;
        }
        let stream = content_encode_stream_id();
        for n in 0..JOBS {
            let Some(job_id) = script_claimed.lock().expect("claimed script").pop_front()
            else {
                return;
            };
            // Each replacement is written before the job it stands in for completes,
            // so the committed depth reads JOBS + 1 and then JOBS, never lower.
            inner
                .write(&Job {
                    id: JobId(format!("replacement-{n}")),
                    stream_id: stream.clone(),
                    submitted_at: queuekit::HLC {
                        physical_time: 100 + n as i64,
                        logical_count: 0,
                        node_id: 1,
                    },
                    priority: 50,
                    payload: Vec::new(),
                    extensions: serde_json::Map::new(),
                })
                .expect("replacement write");
            let depth = script_peer.outstanding_count_for_stream(&stream).expect("peer depth");
            script_min.fetch_min(depth, Ordering::SeqCst);
            inner
                .complete(&job_id, ObservationStatus::Done, Vec::new())
                .expect("terminal commit");
            script_commits.fetch_add(1, Ordering::SeqCst);
            let depth = script_peer.outstanding_count_for_stream(&stream).expect("peer depth");
            script_min.fetch_min(depth, Ordering::SeqCst);
        }
    });

    let fail_claims = Arc::new(AtomicBool::new(false));
    let fail_replies = Arc::new(AtomicBool::new(false));
    let backend: Box<dyn QueueBackend> = Box::new(ScriptedPollBackend {
        inner: PersistenceKitBackend::new(Arc::clone(&queue_storage)),
        attempts: Arc::clone(&attempts),
        busy_claims: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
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
        queue
            .send(&Job {
                id: JobId(format!("steady-{n}")),
                stream_id: content_encode_stream_id(),
                submitted_at: queuekit::HLC { physical_time: 10, logical_count: 0, node_id: 1 },
                priority: 50,
                payload: Vec::new(),
                extensions: serde_json::Map::new(),
            })
            .expect("enqueue");
    }
    let claimed_jobs = queue
        .drain_for_stream(&content_encode_stream_id(), JOBS, drain_now())
        .expect("claim steady jobs");
    assert_eq!(claimed_jobs.len(), JOBS, "every steady job is claimed and in flight");
    claimed.lock().expect("claimed script").extend(claimed_jobs.into_iter().map(|(job, _)| job.id));

    let progress_before = engine.drain_progress.load(Ordering::Acquire);
    let result = engine.await_ingest_drain_within(Duration::ZERO);
    let progress_after = engine.drain_progress.load(Ordering::Acquire);

    assert_eq!(terminal_commits.load(Ordering::SeqCst), JOBS, "every claimed job committed in the poll");
    assert_eq!(
        min_depth.load(Ordering::SeqCst),
        JOBS,
        "the independent connection never read a depth below the constant {JOBS}"
    );
    assert_eq!(progress_after, progress_before, "no work or phase ticks ran while waiting");
    assert!(
        matches!(result, Err(CorpusKitError::DrainTimeout { .. })),
        "a zero-window wait at constant depth times out, got {result:?}"
    );
    assert_eq!(
        attempts.load(Ordering::SeqCst),
        1,
        "terminal completions at constant depth must not re-arm the zero window"
    );
    engine.drop_ingest_queue();
}

/// Work progress restarts the wait with a fresh committed-depth baseline. The
/// first attempt sees depth 5, then queue growth raises it to 20. Real drain work
/// ticks progress but its non-busy reply failure leaves that depth unchanged. The restarted
/// attempt rebases to 20, so one committed completion to 19 is a new low for it,
/// even though 19 sits above the 5 the first attempt observed. The third poll
/// runs only because that low re-armed the wait; nothing else commits.
#[test]
fn work_progress_restart_rebases_committed_depth() {
    const START: usize = 5;
    const ADDED: usize = 15;

    let scratch = crate::test_scratch::ScratchDir::new("work-progress-rebase");
    let (queue_storage, peer, engine, source) = sqlite_queue_fixture(&scratch);
    let attempts = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let progress_at_poll = Arc::new(Mutex::new(Vec::<u64>::new()));
    let peer_after_work = Arc::new(std::sync::atomic::AtomicUsize::new(usize::MAX));
    let peer_after_commit = Arc::new(std::sync::atomic::AtomicUsize::new(usize::MAX));

    let mut added = Vec::new();
    let queue_jobs = Arc::new(Mutex::new(Vec::<Job>::new()));
    let fail_claims = Arc::new(AtomicBool::new(false));
    let fail_replies = Arc::new(AtomicBool::new(true));
    let busy_claims = Arc::new(std::sync::atomic::AtomicUsize::new(0));

    let script_engine = Arc::downgrade(&engine);
    let script_added = Arc::clone(&queue_jobs);
    let script_progress = Arc::clone(&progress_at_poll);
    let script_peer = Arc::clone(&peer);
    let script_work = Arc::clone(&peer_after_work);
    let script_commit = Arc::clone(&peer_after_commit);
    let script: PollScript = Box::new(move |attempt: usize, inner: &PersistenceKitBackend| {
        let engine = script_engine.upgrade().expect("engine alive");
        script_progress
            .lock()
            .expect("progress samples")
            .push(engine.drain_progress.load(Ordering::Acquire));
        match attempt {
            1 => {
                // Queue growth, then a real drain that claims all 20 jobs, prepares
                // them (progress ticks), and fails the reply, leaving them in flight.
                let jobs = std::mem::take(&mut *script_added.lock().expect("added jobs"));
                for job in &jobs {
                    inner.write(job).expect("queue growth write");
                }
                let _ = engine.drain_content_queue_once();
                script_work.store(
                    script_peer
                        .outstanding_count_for_stream(&content_encode_stream_id())
                        .expect("peer depth after work"),
                    Ordering::SeqCst,
                );
            }
            2 => {
                // One committed completion of a claimed job: 20 to 19, above the 5
                // that the first attempt observed.
                inner
                    .complete(&JobId("start-0".to_string()), ObservationStatus::Done, Vec::new())
                    .expect("committed decrease");
                script_commit.store(
                    script_peer
                        .outstanding_count_for_stream(&content_encode_stream_id())
                        .expect("peer depth after commit"),
                    Ordering::SeqCst,
                );
            }
            _ => {}
        }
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

    for n in 0..START + ADDED {
        let record = source
            .put(&format!("work restart fixture {n}"), &format!("drawer-restart-{n}"), 10)
            .expect("put source");
        let id = if n < START {
            format!("start-{n}")
        } else {
            format!("added-{}", n - START)
        };
        let job = Job {
            id: JobId(id),
            stream_id: content_encode_stream_id(),
            submitted_at: queuekit::HLC { physical_time: 10 + n as i64, logical_count: 0, node_id: 1 },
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
        };
        if n < START {
            queue.send(&job).expect("enqueue start job");
        } else {
            added.push(job);
        }
    }
    *queue_jobs.lock().expect("added jobs") = added;

    let result = engine.await_ingest_drain_within(Duration::ZERO);
    let samples = progress_at_poll.lock().expect("progress samples").clone();
    let peer_pending = peer
        .pending_count_for_stream(&content_encode_stream_id())
        .expect("peer pending count");
    let peer_in_flight = peer
        .in_flight_count_for_stream(&content_encode_stream_id())
        .expect("peer in-flight count");

    assert_eq!(attempts.load(Ordering::SeqCst), 3, "the restart's new low re-arms the wait once");
    assert_eq!(samples.len(), 3, "one progress sample per poll");
    assert!(
        samples[0] < samples[1],
        "the first poll's real drain work ticked progress before the restart"
    );
    assert_eq!(
        samples[1], samples[2],
        "the committed completion and the third poll ran no progress ticks"
    );
    assert_eq!(
        peer_after_work.load(Ordering::SeqCst),
        START + ADDED,
        "after the work the independent connection reads all 20 jobs outstanding"
    );
    assert_eq!(
        peer_after_commit.load(Ordering::SeqCst),
        START + ADDED - 1,
        "after one committed completion the independent connection reads 19"
    );
    assert_eq!(
        result,
        Err(CorpusKitError::DrainTimeout { pending: 0, in_flight: START + ADDED - 1 }),
        "after the third poll no new low commits, so the wait times out at depth 19"
    );
    assert_eq!(
        (peer_pending, peer_in_flight),
        (0, START + ADDED - 1),
        "the independent connection ends with 19 jobs in flight and none pending"
    );
    engine.drop_ingest_queue();
}
