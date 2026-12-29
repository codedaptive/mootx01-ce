// codechi:test rit
//! EstateHost tests that wait on real threads, channels and a named pipe:
//! integration. The EstateHost contract is ARIA_MCP_SPEC.md §11.7 Estate hosts
//! and mounts; the case numbering and most other cases are in the unit
//! program (`tests/estate_host_tests.rs`), and T2 is in the validation program
//! (`tests/validation/estate_host_tests.rs`). Each estate is in memory in one
//! shared coordinator; the only files written go into a `ScratchDir` the test owns.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aria_mcp::estate_host::{EstateDutyState, EstateHost, EstateHostOwnership, EstatePidMarker};
use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::brain::duty_queue::DutyKind;

use crate::hermetic_config::hermetic_config;
use crate::open_transient_mount::open_transient_mount;
use crate::scratch;
use scratch::ScratchDir;

#[test]
fn resident_workers_end_quietly_when_the_estate_closes() {
    let registry = EstateRegistry::new_inmemory();
    let estate = open_transient_mount(&registry);
    let handle = estate.handle;
    let (_pool, mut config) = hermetic_config(EstateHostOwnership::Caller);
    config.duty_cadence_secs = 1;
    config.fast_cadence_secs = 1;
    config.slow_duty_secs = 1;
    config.anomaly_sweep_secs = 1;
    assert!(aria_mcp::build_fact_extraction_cycle(&estate.coord, handle, config.settings_directory.as_deref(), None).is_none(),
        "the fact-extraction slot must be empty");
    let mut host = EstateHost::new(estate, config);
    host.start().expect("host must start");
    assert_eq!(host.live_worker_count(), 11, "all resident workers must start");

    registry.coord.lock().unwrap().close(&handle).expect("estate must close");
    let deadline = Instant::now() + Duration::from_secs(10);
    while host.live_worker_count() != 0 && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(host.live_worker_count(), 0, "workers must exit without host stop");
}

#[test]
fn enqueue_signal_duty_answers_zero_for_a_closed_estate() {
    let registry = EstateRegistry::new_inmemory();
    let estate = open_transient_mount(&registry);
    estate.coord.lock().unwrap().close(&estate.handle).expect("estate must close");
    let cases = [DutyKind::AnomalySweep, DutyKind::SpanEncode, DutyKind::FactExtraction];
    let mut failed = Vec::new();
    for kind in cases {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            assert_eq!(aria_mcp::estate_host::enqueue_signal_duty(&estate.coord, &estate.handle, kind), Ok(0), "{kind:?}");
        })).is_err() {
            failed.push(kind);
        }
    }
    assert!(failed.is_empty(), "failed duty kinds: {failed:?}");
}

// ---------------------------------------------------------------------------
// T8: stop between claims, not cancellation. A channel holds the test worker's
// claim until stop is in flight. Stop must join that claim before returning,
// without starting a later claim.
// ---------------------------------------------------------------------------

#[test]
fn t08_stop_mid_claim_waits_for_that_claim_and_starts_no_next_claim() {
    let registry = EstateRegistry::new_inmemory();
    let claims_started = Arc::new(AtomicUsize::new(0));
    let claims_completed = Arc::new(AtomicUsize::new(0));
    let completion_order = Arc::new(Mutex::new(Vec::new()));
    let started_in_body = Arc::clone(&claims_started);
    let completed_in_body = Arc::clone(&claims_completed);
    let order_in_body = Arc::clone(&completion_order);
    let (started_tx, started_rx) = std::sync::mpsc::channel();
    let (release_tx, release_rx) = std::sync::mpsc::channel();
    let body: Box<dyn FnMut() -> std::ops::ControlFlow<()> + Send + 'static> = Box::new(move || {
        started_in_body.fetch_add(1, Ordering::SeqCst);
        started_tx.send(()).unwrap();
        release_rx.recv_timeout(Duration::from_secs(5)).expect("release the in-flight claim");
        completed_in_body.fetch_add(1, Ordering::SeqCst);
        order_in_body.lock().unwrap().push("claim_completed");
        std::ops::ControlFlow::Continue(())
    });

    let (_pool, mut config) = hermetic_config(EstateHostOwnership::Host);
    config.duty_cadence_secs = 1;
    let mut host = EstateHost::new(open_transient_mount(&registry), config);
    host.add_test_worker(body);
    host.start().expect("host must start");

    started_rx.recv_timeout(Duration::from_secs(5)).expect("the test worker must begin a claim");
    assert_eq!(
        claims_completed.load(Ordering::SeqCst),
        0,
        "the claim must still be in flight when stop is issued, or this test proves nothing"
    );

    let status = host.status();
    let issued = Instant::now();
    let order_on_stop = Arc::clone(&completion_order);
    let (stopped_tx, stopped_rx) = std::sync::mpsc::channel();
    let stopper = std::thread::spawn(move || {
        let report = host.stop();
        order_on_stop.lock().unwrap().push("stop_returned");
        stopped_tx.send(report).unwrap();
    });
    // Duty state has no change notification. Observe that stop has begun before
    // checking that it remains blocked by the channel-held claim.
    let deadline = Instant::now() + Duration::from_secs(5);
    while status.duty_state() != EstateDutyState::Stopped {
        assert!(Instant::now() < deadline, "stop must begin while the claim is held");
        std::thread::sleep(Duration::from_millis(1));
    }
    // This negative wait must expire while the claim is held; a stop-return
    // notification, including one queued before this read, is a failure.
    assert!(matches!(stopped_rx.recv_timeout(Duration::from_millis(50)),
        Err(std::sync::mpsc::RecvTimeoutError::Timeout)),
        "stop must not return while its in-flight claim is held");
    release_tx.send(()).unwrap();
    let report = stopped_rx.recv_timeout(Duration::from_secs(5)).expect("stop must return after claim release");
    stopper.join().expect("stop must join the held claim");
    assert_eq!(*completion_order.lock().unwrap(), ["claim_completed", "stop_returned"],
        "the claim must complete before stop returns");
    let latency = issued.elapsed();
    println!("EstateHost T8: stop issued mid-claim returned after {latency:?}");

    assert_eq!(
        claims_completed.load(Ordering::SeqCst),
        1,
        "stop must return only after the in-flight claim has completed"
    );
    assert_eq!(
        claims_started.load(Ordering::SeqCst),
        1,
        "no claim may start after stop was requested"
    );
    assert_eq!(report.live_workers_at_close, 0, "no worker may still be live at close");
}

/// `starting` is what the listing reads while a start is in flight. The marker
/// write is the step after `starting` is set that can wait: its path is a named
/// pipe, so the host's write blocks until a reader opens the pipe. The test holds
/// the start on that write, reads the duty state from this thread, then opens the
/// pipe, which lets the start finish.
#[cfg(unix)]
#[test]
fn duty_state_reads_starting_while_a_start_is_in_flight() {
    use std::io::Read;

    let registry = EstateRegistry::new_inmemory();
    let estate = open_transient_mount(&registry);
    let (_pool, mut config) = hermetic_config(EstateHostOwnership::Host);
    let dir = ScratchDir::new("estate-host-starting");
    let marker_path = dir.join("estate.pid");
    let made = std::process::Command::new("mkfifo")
        .arg(&marker_path)
        .status()
        .expect("mkfifo must run");
    assert!(made.success(), "mkfifo must create the marker pipe");
    config.marker = Some(EstatePidMarker {
        path: marker_path.clone(),
        contents: "estate-host-starting\n".to_owned(),
    });
    let mut host = EstateHost::new(estate, config);
    let status = host.status();

    let starter = std::thread::spawn(move || {
        let outcome = host.start();
        (host, outcome)
    });

    // The duty-state view has no notification seam; the FIFO keeps Starting
    // stable while this bounded poll observes the real marker-open event.
    let deadline = Instant::now() + Duration::from_secs(10);
    while status.duty_state() != EstateDutyState::Starting {
        assert!(
            Instant::now() < deadline,
            "the duty state never read starting: {:?}",
            status.duty_state()
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    // The start is held inside its marker write, so the state stays `starting`.
    assert_eq!(status.duty_state(), EstateDutyState::Starting);

    let mut written = String::new();
    std::fs::File::open(&marker_path)
        .expect("the marker pipe opens for reading")
        .read_to_string(&mut written)
        .expect("the marker pipe reads to the writer's end");
    let (mut host, outcome) = starter.join().expect("the start thread must not panic");
    outcome.expect("the start must succeed once the marker is written");
    assert_eq!(written, "estate-host-starting\n", "the marker carries the configured contents");
    assert_eq!(status.duty_state(), EstateDutyState::Running, "a completed start reads running");

    host.stop();
    assert_eq!(status.duty_state(), EstateDutyState::Stopped, "a stopped host reads stopped");
    assert!(!marker_path.exists(), "stop removes the marker the start wrote");
}
