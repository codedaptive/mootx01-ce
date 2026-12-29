// codechi:test zit
use super::super::*;
use super::support::*;
use crate::CorpusContentChange;
use crate::CorpusContentSource as _;

#[test]
fn busy_pass_advances_no_progress() {
    let f = busy_fixture("drawer-busy-progress", "busy store fixture text");
    f.enqueue(
        "job-held-remove",
        ContentIndexJob::from_change(
            &CorpusContentChange::Remove { id: f.record_id.clone(), revision: 2 },
            None,
        ),
        11,
    );
    // The independent job samples progress after both the busy upsert
    // and its held remove, before any batch phase can advance it.
    f.enqueue(
        "job-independent-remove",
        ContentIndexJob::from_change(
            &CorpusContentChange::Remove {
                id: "drawer-independent".to_string(),
                revision: 1,
            },
            None,
        ),
        12,
    );
    let samples = Arc::new(std::sync::Mutex::new(Vec::new()));
    let hook_samples = Arc::clone(&samples);
    let engine = Arc::downgrade(&f.engine);
    f.engine.arm_ingest_failure_hook(Some(Box::new(move |_id: &str| {
        hook_samples.lock().expect("progress samples").push(
            engine.upgrade().expect("live engine").drain_progress.load(Ordering::Acquire),
        );
        Err(busy_error())
    })));

    for pass_number in 1..=2 {
        let before = f.engine.drain_progress.load(Ordering::Acquire);
        let pass = f.engine.drain_content_with_queue(&f.queue).expect("busy pass");
        assert_eq!((pass.claimed, pass.deferred_busy), (3, 3));
        assert_eq!((f.pending(), f.in_flight(), f.completed()), (3, 0, 0));
        let observed = std::mem::take(&mut *samples.lock().expect("progress samples"));
        assert_eq!(
            observed, vec![before; 2],
            "pass {pass_number}: busy deferrals and same-content holds are not per-job progress"
        );
        assert_eq!(
            f.engine.drain_progress.load(Ordering::Acquire) - before, 0,
            "pass {pass_number}: a pass whose every job is deferred or held completes \
             nothing, so its batch phases are not progress either"
        );
    }
}

#[test]
fn completed_work_advances_batch_phases() {
    let f = busy_fixture("drawer-phase-progress", "busy store fixture text");
    f.enqueue(
        "job-busy-remove",
        ContentIndexJob::from_change(
            &CorpusContentChange::Remove { id: "drawer-elsewhere".to_string(), revision: 1 },
            None,
        ),
        11,
    );
    f.engine.arm_ingest_failure_hook(Some(Box::new(|id: &str| {
        if id == "drawer-elsewhere" { Err(busy_error()) } else { Ok(()) }
    })));

    let before = f.engine.drain_progress.load(Ordering::Acquire);
    let pass = f.engine.drain_content_with_queue(&f.queue).expect("mixed pass");
    assert_eq!((pass.claimed, pass.deferred_busy), (2, 1));
    assert!(f.searchable(), "the upsert completed and committed");
    assert_eq!(
        f.engine.drain_progress.load(Ordering::Acquire) - before, 6,
        "one completed job plus the five batch phase boundaries; the busy remove adds nothing"
    );

    // The deferred remove alone: it is the first job of its batch, so the
    // flush ahead of it writes nothing this batch completed and is no tick.
    f.engine.arm_ingest_failure_hook(None);
    let before = f.engine.drain_progress.load(Ordering::Acquire);
    let pass = f.engine.drain_content_with_queue(&f.queue).expect("remove pass");
    assert_eq!((pass.claimed, pass.deferred_busy), (1, 0));
    assert_eq!(
        f.engine.drain_progress.load(Ordering::Acquire) - before, 6,
        "the completed remove plus the five batch phase boundaries"
    );
    assert_eq!((f.pending(), f.in_flight(), f.completed()), (0, 0, 2));
}

/// The shipping wait against a store that stays busy: the worker retries
/// at most 2 s apart, so every 3 s window sees a busy pass. Those passes
/// complete nothing; the wait must time out rather than re-arm on them.
/// Bounded: a wait still re-arming after 10 s is the failure, and stopping
/// the worker then ends it within two windows.
#[test]
fn busy_passes_do_not_re_arm_the_wait() {
    let f = busy_fixture("drawer-always-busy", "busy store fixture text");
    let (entered_tx, entered_rx) = std::sync::mpsc::channel();
    let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let hook_calls = Arc::clone(&calls);
    f.engine.arm_ingest_failure_hook(Some(Box::new(move |_id: &str| {
        if hook_calls.fetch_add(1, Ordering::SeqCst) == 0 {
            entered_tx.send(()).expect("notify first busy attempt");
        }
        Err(busy_error())
    })));
    let record = f.source.record(&f.record_id).expect("record").expect("live");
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
    entered_rx.recv_timeout(Duration::from_secs(10)).expect("worker met the busy store");

    let progress_before = f.engine.drain_progress.load(Ordering::Acquire);
    let calls_before = calls.load(Ordering::SeqCst);
    let (done_tx, done_rx) = std::sync::mpsc::channel();
    let waiter_engine = Arc::clone(&f.engine);
    let waiter = std::thread::spawn(move || {
        let result = waiter_engine.await_ingest_drain_within(Duration::from_secs(3));
        done_tx.send(()).expect("signal the wait ended");
        result
    });
    let ended_in_bound = done_rx.recv_timeout(Duration::from_secs(10)).is_ok();
    let busy_attempts = calls.load(Ordering::SeqCst) - calls_before;
    let progress = f.engine.drain_progress.load(Ordering::Acquire) - progress_before;
    f.engine.drop_ingest_queue();
    let result = waiter.join().expect("waiter thread");

    assert!(busy_attempts >= 1, "the worker kept meeting the busy store during the wait");
    assert!(
        ended_in_bound,
        "the wait was still re-arming after 10 s on {busy_attempts} busy attempts \
         ({progress} progress ticks); outcome once the worker stopped: {result:?}"
    );
    assert!(
        matches!(result, Err(CorpusKitError::DrainTimeout { .. })),
        "a wait with only busy passes ends in DrainTimeout, got {result:?}"
    );
    assert_eq!(progress, 0, "busy passes are not drain progress");
}

#[test]
fn busy_backoff_doubles_from_50_ms_to_the_2_s_ceiling() {
    let mut pause = None;
    let mut seen = Vec::new();
    for _ in 0..8 {
        let next = next_busy_backoff(pause);
        seen.push(next.as_millis());
        pause = Some(next);
    }
    assert_eq!(seen, vec![50, 100, 200, 400, 800, 1600, 2000, 2000]);
}
