// codechi:test zit
use super::super::*;
use super::support::*;
use crate::CorpusContentChange;
use crate::CorpusContentSource as _;
use std::time::Instant;

#[test]
fn busy_store_leaves_the_job_pending_and_never_blocks_it() {
    let f = busy_fixture("drawer-busy", "busy store fixture text");
    // The store is busy for the first two attempts, then clears.
    let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let hook_calls = Arc::clone(&calls);
    f.engine.arm_ingest_failure_hook(Some(Box::new(move |_id: &str| {
        if hook_calls.fetch_add(1, Ordering::SeqCst) < 2 {
            Err(busy_error())
        } else {
            Ok(())
        }
    })));

    for pass_number in 1..=2 {
        let pass = f.engine.drain_content_with_queue(&f.queue).expect("busy pass");
        assert_eq!((pass.claimed, pass.deferred_busy), (1, 1), "pass {pass_number}");
        assert_eq!(f.pending(), 1, "the busy job is back on the pending frontier");
        assert_eq!(f.in_flight(), 0, "nothing stays claimed");
        assert_eq!(f.completed(), 0, "a busy job is never replied");
    }
    // One attempt per pass: the busy store does not burn the in-place
    // retry budget (CONTENT_INGEST_MAX_ATTEMPTS would have made it 6).
    assert_eq!(calls.load(Ordering::SeqCst), 2);

    let pass = f.engine.drain_content_with_queue(&f.queue).expect("clear pass");
    assert_eq!((pass.claimed, pass.deferred_busy), (1, 0));
    assert_eq!((f.pending(), f.in_flight(), f.completed()), (0, 0, 1));
    assert!(f.searchable(), "the record is indexed once the store clears");
    assert_eq!(
        f.engine.ingest_blocked_owed().expect("owed"),
        0,
        "a busy store never blocks the record"
    );
}

#[test]
fn a_non_busy_failure_still_blocks_after_the_attempt_limit() {
    let f = busy_fixture("drawer-broken", "busy store fixture text");
    let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let hook_calls = Arc::clone(&calls);
    f.engine.arm_ingest_failure_hook(Some(Box::new(move |_id: &str| {
        hook_calls.fetch_add(1, Ordering::SeqCst);
        Err(CorpusKitError::StoreUnavailable(
            "SqliteFailure(Error { code: DiskFull, extended_code: 13 }, None)".to_string(),
        ))
    })));

    let pass = f.engine.drain_content_with_queue(&f.queue).expect("pass");
    assert_eq!((pass.claimed, pass.deferred_busy), (1, 0));
    assert_eq!(calls.load(Ordering::SeqCst), CONTENT_INGEST_MAX_ATTEMPTS);
    assert_eq!(
        (f.pending(), f.in_flight(), f.completed()),
        (0, 0, 1),
        "the job is terminal: replied, off both frontiers"
    );
    assert!(!f.searchable());
    assert_eq!(
        f.engine.ingest_blocked_owed().expect("owed"),
        1,
        "the blocked record is owed its index even though the queue reads empty"
    );
}

#[test]
fn a_blocked_record_stops_being_owed_once_it_is_indexed() {
    let f = busy_fixture("drawer-repaired", "busy store fixture text");
    f.engine
        .arm_ingest_failure_hook(Some(Box::new(|_id: &str| {
            Err(CorpusKitError::StoreUnavailable("disk I/O error".to_string()))
        })));
    f.engine.drain_content_with_queue(&f.queue).expect("blocked pass");
    assert_eq!(f.engine.ingest_blocked_owed().expect("owed"), 1);

    // Repair: the fault clears and a sweep re-enqueues the record, as
    // GLK's reindex sweep (`sweep_reindex_missing`) does for every record with no index state.
    f.engine.arm_ingest_failure_hook(None);
    let record = f.source.record(&f.record_id).expect("record").expect("live");
    f.enqueue(
        "job-repair",
        ContentIndexJob::from_change(
            &CorpusContentChange::Upsert {
                id: record.id,
                revision: record.revision,
                digest: record.digest,
            },
            None,
        ),
        11,
    );
    f.engine.drain_content_with_queue(&f.queue).expect("repair pass");
    assert!(f.searchable());
    assert_eq!(f.engine.ingest_blocked_owed().expect("owed"), 0);
}

/// Gate G5, content-engine twin. A permanent refusal (CounterExhausted: the chunk clock has no
/// successor) is not retried. The hook is the test seam, and it fails on the first attempt: the
/// job is replied Blocked at once, the record is owed its index, and the refusal is kept with
/// the blocked entry.
#[test]
fn a_permanent_refusal_blocks_on_the_first_attempt_and_is_recorded() {
    let f = busy_fixture("drawer-refused", "busy store fixture text");
    let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let hook_calls = Arc::clone(&calls);
    f.engine.arm_ingest_failure_hook(Some(Box::new(move |_id: &str| {
        hook_calls.fetch_add(1, Ordering::SeqCst);
        Err(CorpusKitError::CounterExhausted)
    })));

    let pass = f.engine.drain_content_with_queue(&f.queue).expect("refused pass");
    assert_eq!((pass.claimed, pass.deferred_busy), (1, 0));
    assert_eq!(calls.load(Ordering::SeqCst), 1, "a permanent refusal is not retried");
    assert_eq!(
        (f.pending(), f.in_flight(), f.completed()),
        (0, 0, 1),
        "replied Blocked: the job is terminal and off both frontiers"
    );
    assert_eq!(f.terminal_statuses(), vec!["blocked".to_string()], "the persisted reply is Blocked, not Done");
    let second = f.engine.drain_content_with_queue(&f.queue).expect("second pass");
    assert_eq!((second.claimed, second.deferred_busy), (0, 0), "a second drain claims no work");
    assert_eq!(calls.load(Ordering::SeqCst), 1, "a second drain must not retry the refusal");
    assert_eq!(f.terminal_statuses(), vec!["blocked".to_string()], "the second drain leaves the reply Blocked");
    assert!(!f.searchable());
    assert_eq!(f.engine.ingest_blocked_owed().expect("owed"), 1);
    assert_eq!(
        f.engine.ingest_refused_content().expect("refused content"),
        std::collections::BTreeMap::from([(f.record_id.clone(), CorpusKitError::CounterExhausted)]),
    );
}

/// The refused record leaves the refused map when its blocked entry heals, as the owed count does:
/// once the fault clears and a sweep re-enqueues the record, the repair pass indexes it and the map is empty.
#[test]
fn a_refused_record_leaves_the_refused_map_once_it_is_indexed() {
    let f = busy_fixture("drawer-refused-repaired", "busy store fixture text");
    f.engine.arm_ingest_failure_hook(Some(Box::new(|_id: &str| Err(CorpusKitError::CounterExhausted))));
    f.engine.drain_content_with_queue(&f.queue).expect("refused pass");
    assert_eq!(f.engine.ingest_refused_content().expect("refused content").len(), 1);

    f.engine.arm_ingest_failure_hook(None);
    let record = f.source.record(&f.record_id).expect("record").expect("live");
    f.enqueue(
        "job-refused-repair",
        ContentIndexJob::from_change(
            &CorpusContentChange::Upsert {
                id: record.id,
                revision: record.revision,
                digest: record.digest,
            },
            None,
        ),
        12,
    );
    f.engine.drain_content_with_queue(&f.queue).expect("repair pass");
    assert!(f.searchable());
    assert!(f.engine.ingest_refused_content().expect("refused content").is_empty());
    assert_eq!(f.engine.ingest_blocked_owed().expect("owed"), 0);
}

#[test]
fn a_busy_job_holds_back_later_jobs_for_the_same_content() {
    let f = busy_fixture("drawer-ordered", "busy store fixture text");
    // A remove for the same content queued behind the busy upsert must
    // not run ahead of it: replayed later it would clear a newer index.
    f.enqueue(
        "job-remove",
        ContentIndexJob::from_change(
            &CorpusContentChange::Remove { id: f.record_id.clone(), revision: 2 },
            None,
        ),
        12,
    );
    let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let hook_calls = Arc::clone(&calls);
    f.engine.arm_ingest_failure_hook(Some(Box::new(move |_id: &str| {
        hook_calls.fetch_add(1, Ordering::SeqCst);
        Err(busy_error())
    })));

    let pass = f.engine.drain_content_with_queue(&f.queue).expect("pass");
    assert_eq!((pass.claimed, pass.deferred_busy), (2, 2));
    assert_eq!(calls.load(Ordering::SeqCst), 1, "the remove was not attempted");
    assert_eq!((f.pending(), f.in_flight(), f.completed()), (2, 0, 0));
}

#[test]
fn the_drain_worker_backs_off_and_indexes_once_the_store_clears() {
    let f = busy_fixture("drawer-worker", "busy store fixture text");
    // This test drives the engine's own mounted queue and drain worker;
    // the fixture's separate queue is not used.
    let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let hook_calls = Arc::clone(&calls);
    f.engine.arm_ingest_failure_hook(Some(Box::new(move |_id: &str| {
        if hook_calls.fetch_add(1, Ordering::SeqCst) < 2 {
            Err(busy_error())
        } else {
            Ok(())
        }
    })));
    let record = f.source.record(&f.record_id).expect("record").expect("live");
    let started = Instant::now();
    f.engine
        .enqueue_change(
            &ContentIndexJob::from_change(
                &CorpusContentChange::Upsert {
                    id: record.id,
                    revision: record.revision,
                    digest: record.digest,
                },
                None,
            ),
            10,
        )
        .expect("enqueue on the mounted queue");
    f.engine.await_ingest_drain().expect("drain settles");
    // Two busy passes pause 50 ms then 100 ms before the third succeeds.
    assert!(started.elapsed() >= Duration::from_millis(150));
    assert_eq!(calls.load(Ordering::SeqCst), 3);
    assert!(f.searchable());
    assert_eq!(f.engine.ingest_blocked_owed().expect("owed"), 0);
    f.engine.drop_ingest_queue();
}
