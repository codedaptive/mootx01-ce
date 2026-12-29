use super::super::*;
use super::late_busy_support::late_busy_fixture;
use super::scripted_poll_support::ScriptedPollBackend;
use super::support::busy_fixture;

#[test]
fn drain_once_returns_zero_on_a_busy_claim() {
    let f = busy_fixture("drain-once-claim", "busy store fixture text");
    let fail_claims = Arc::new(AtomicBool::new(false));
    let busy_claims = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let backend: Box<dyn QueueBackend> = Box::new(ScriptedPollBackend {
        inner: PersistenceKitBackend::new(Arc::clone(&f.queue_storage)),
        attempts: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        busy_claims: Arc::clone(&busy_claims),
        fail_claims: Arc::clone(&fail_claims),
        fail_replies: Arc::new(AtomicBool::new(false)),
        script: Box::new(|_, _| {}),
    });
    *f.engine.queue_state().lock().expect("queue state") = Some(ContentQueueState {
        queue: Arc::new(QueueKit::new(backend)),
        terminal_completions: Arc::new(ContentTerminalCompletions::default()),
        stop: Arc::new(AtomicBool::new(false)),
        worker: None,
        lease_trace: Arc::new(DrainLeaseTrace::default()),
    });
    assert!(matches!(f.engine.drain_content_queue_once(), Ok(1)));
    let progress = f.engine.drain_progress.load(Ordering::Acquire);
    assert!(progress > 0);
    fail_claims.store(true, Ordering::SeqCst);

    let result = f.engine.drain_content_queue_once();
    assert_eq!(busy_claims.load(Ordering::SeqCst), 1);
    assert_eq!(f.engine.drain_busy_failure.load(Ordering::Acquire), progress);
    assert!(!f.engine.has_drain_progress_since(0));
    assert!(matches!(result, Ok(0)), "busy claim must defer, got {result:?}");
}

#[test]
fn drain_once_returns_zero_on_a_busy_batch() {
    for table in ["iix_termfreqs", "corpus_index_state"] {
        let (f, control) = late_busy_fixture(&format!("drain-once-batch-{table}"), "busy store fixture text");
        *control.target.lock().expect("target table") = Some(table);
        let backend: Box<dyn QueueBackend> =
            Box::new(PersistenceKitBackend::new(Arc::clone(&f.queue_storage)));
        *f.engine.queue_state().lock().expect("queue state") = Some(ContentQueueState {
            queue: Arc::new(QueueKit::new(backend)),
            terminal_completions: Arc::new(ContentTerminalCompletions::default()),
            stop: Arc::new(AtomicBool::new(false)),
            worker: None,
            lease_trace: Arc::new(DrainLeaseTrace::default()),
        });
        let mark = f.engine.drain_progress.load(Ordering::Acquire);

        let result = f.engine.drain_content_queue_once();
        let progress = f.engine.drain_progress.load(Ordering::Acquire);
        assert_eq!(control.failures.load(Ordering::SeqCst), 1, "{table}");
        assert!(progress > 0, "{table}: no completed progress");
        assert!(progress > mark, "{table}: no progress after mark");
        assert_eq!(f.engine.drain_busy_failure.load(Ordering::Acquire), progress, "{table}");
        assert!(!f.engine.has_drain_progress_since(mark), "{table}");
        assert_eq!((f.pending(), f.in_flight()), (1, 0), "{table}");
        assert!(matches!(result, Ok(0)), "{table}: busy batch must defer, got {result:?}");
    }
}

#[test]
fn drain_once_still_fails_on_a_non_busy_error() {
    let f = busy_fixture("drain-once-error", "busy store fixture text");
    let backend: Box<dyn QueueBackend> = Box::new(ScriptedPollBackend {
        inner: PersistenceKitBackend::new(Arc::clone(&f.queue_storage)),
        attempts: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        busy_claims: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        fail_claims: Arc::new(AtomicBool::new(false)),
        fail_replies: Arc::new(AtomicBool::new(true)),
        script: Box::new(|_, _| {}),
    });
    *f.engine.queue_state().lock().expect("queue state") = Some(ContentQueueState {
        queue: Arc::new(QueueKit::new(backend)),
        terminal_completions: Arc::new(ContentTerminalCompletions::default()),
        stop: Arc::new(AtomicBool::new(false)),
        worker: None,
        lease_trace: Arc::new(DrainLeaseTrace::default()),
    });

    let result = f.engine.drain_content_queue_once();
    assert!(matches!(result, Err(ref error) if !error.is_store_busy()),
        "non-busy failure must propagate, got {result:?}");
}
