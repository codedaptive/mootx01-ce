// codechi:test zit
use super::super::*;
use super::late_busy_support::*;
use crate::CorpusContentChange;
use crate::CorpusContentSource as _;
use std::time::Instant;

/// Late-busy retries invalidate their preparation ticks; a subsequent clear
/// pass advances beyond that watermark and completes the same pending job.
#[test]
fn late_busy_pass_invalidates_progress_until_a_clear_pass_completes() {
    for table in ["iix_termfreqs", "corpus_index_state"] {
        let (f, control) = late_busy_fixture(table, "busy store fixture text");
        *control.target.lock().expect("target table") = Some(table);
        assert!(!f.engine.has_drain_progress_since(0));
        for _ in 0..3 {
            let mark = f.engine.drain_progress.load(Ordering::Acquire);
            let result = f.engine.drain_content_with_queue(&f.queue);
            assert!(matches!(result, Err(ref error) if error.is_store_busy()));
            let progress = f.engine.drain_progress.load(Ordering::Acquire);
            assert!(progress > mark, "preparation finished before the late busy write");
            assert_eq!(f.engine.drain_busy_failure.load(Ordering::Acquire), progress);
            assert!(!f.engine.has_drain_progress_since(mark),
                "{table}: ticks invalidated by a late-busy pass must not re-arm the waiter");
            assert_eq!((f.pending(), f.in_flight(), f.completed()), (1, 0, 0));
            assert!(!f.engine.indexed_content_ids().expect("indexed ids").contains(&f.record_id));
        }
        assert_eq!(control.failures.load(Ordering::SeqCst), 3);
        *control.target.lock().expect("target table") = None;
        let mark = f.engine.drain_progress.load(Ordering::Acquire);
        let pass = f.engine.drain_content_with_queue(&f.queue).expect("clear pass");
        assert_eq!((pass.claimed, pass.deferred_busy), (1, 0));
        assert!(f.engine.has_drain_progress_since(mark), "clear-pass ticks follow the busy failure");
        let settled = f.engine.drain_progress.load(Ordering::Acquire);
        assert!(!f.engine.has_drain_progress_since(settled), "an unchanged attempt mark cannot re-arm");
        assert_eq!((f.pending(), f.in_flight(), f.completed()), (0, 0, 1));
        assert!(f.searchable(), "the job is searchable once the store clears");
    }
}

/// Exercise the public barrier with only late-busy retries. A watchdog stops
/// the worker on failure, so even a re-arming waiter is joined before return.
fn assert_late_busy_barrier_times_out(table: &'static str) {
    let (f, control) = late_busy_fixture(table, "busy store fixture text");
    *control.target.lock().expect("target table") = Some(table);
    let record = f.source.record(&f.record_id).expect("record").expect("live");
    f.engine.enqueue_change(
        &ContentIndexJob::from_change(&CorpusContentChange::Upsert {
            id: record.id, revision: record.revision, digest: record.digest,
        }, None), 10,
    ).expect("enqueue on the mounted queue");
    let entered = Instant::now();
    while control.failures.load(Ordering::SeqCst) == 0 && entered.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(5));
    }
    let reached_late_write = control.failures.load(Ordering::SeqCst) > 0;
    let failures_before = control.failures.load(Ordering::SeqCst);
    let progress_before = f.engine.drain_progress.load(Ordering::Acquire);
    let (done_tx, done_rx) = std::sync::mpsc::channel();
    let waiter_engine = Arc::clone(&f.engine);
    let started = Instant::now();
    let waiter = std::thread::spawn(move || {
        let result = waiter_engine.await_ingest_drain_within(Duration::from_secs(3));
        let _ = done_tx.send(started.elapsed());
        result
    });
    let ended_at = done_rx.recv_timeout(Duration::from_secs(10)).ok();
    let failures_during = control.failures.load(Ordering::SeqCst) - failures_before;
    let progress_during = f.engine.drain_progress.load(Ordering::Acquire) - progress_before;
    let depth = f.engine.ingest_queue_depth().expect("outstanding depth");
    let checkpointed = f.engine.indexed_content_ids().expect("indexed ids").contains(&f.record_id);
    f.engine.drop_ingest_queue();
    let result = waiter.join().expect("waiter thread");
    assert!(reached_late_write, "{table}: the worker reached the late write");
    assert!(failures_during > 0, "{table}: retries continued during the wait");
    assert!(progress_during > 0, "{table}: preparation advanced the raw counter");
    assert_eq!(depth.0 + depth.1, 1, "the same job remains outstanding");
    assert!(!checkpointed, "no checkpoint committed");
    assert!(ended_at.is_some_and(|elapsed| elapsed < Duration::from_secs(10)),
        "{table}: the 3 s barrier kept re-arming past 10 s on late-busy progress");
    assert!(matches!(result, Err(CorpusKitError::DrainTimeout { .. })),
        "{table}: a late-busy barrier must end in DrainTimeout, got {result:?}");
}

/// A postings or checkpoint/counts transaction that is always busy cannot
/// keep the barrier alive. Each table is its own test, so the two 3 s
/// barrier windows run as separate tests.
#[test]
fn late_busy_times_out_the_live_barrier_iix_termfreqs() {
    assert_late_busy_barrier_times_out("iix_termfreqs");
}

/// Checkpoint/counts-table twin of
/// `late_busy_times_out_the_live_barrier_iix_termfreqs`; see that test.
#[test]
fn late_busy_times_out_the_live_barrier_corpus_index_state() {
    assert_late_busy_barrier_times_out("corpus_index_state");
}
