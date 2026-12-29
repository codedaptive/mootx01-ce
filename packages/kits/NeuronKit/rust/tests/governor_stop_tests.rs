// codechi:test rit
//! governor_stop_tests.rs — stop, join and interruptible sleep for the Rust AutonomicGovernor.
//!
//! Covers stop, join and the interruptible inter-tick sleep. After a stop and join, no
//! governor thread survives.
//!
//! The governor loop tests use a 60 000 ms base tick. A loop that sleeps the whole base tick
//! instead of waking on stop fails the `< 2 s` bounds below. The `GovernorStop` primitive
//! tests use short explicit timeouts and do not depend on the base tick.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use genius_locus_kit::coordinator::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore as LocusDrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;

use neuron_kit::autonomic_governor::{AutonomicGovernor, GovernorStop};

/// Base tick used by every test. Long on purpose: a stop that waited out a whole base
/// tick would take 60 s and fail the timing bounds.
const LONG_BASE_TICK_MS: u64 = 60_000;

/// Upper bound on how long a stop-to-exit may take. Well under one base tick.
const EXIT_BOUND: Duration = Duration::from_secs(2);

/// Pool artifacts a governor fixture points at inside `temp_dir()`. Removed on drop, so
/// the files go away on every exit path: a normal return, a failed assertion, or a panic.
struct FixturePaths {
    pool_dir: PathBuf,
    pool_table: PathBuf,
}

impl Drop for FixturePaths {
    fn drop(&mut self) {
        // Best effort: the governor writes these lazily, so either may never exist, and a
        // cleanup error must not mask the failure that is unwinding.
        let _ = std::fs::remove_dir_all(&self.pool_dir);
        let _ = std::fs::remove_file(&self.pool_table);
    }
}

/// Build a governor over a fresh in-memory estate with a 60 s base tick.
///
/// Returns the governor, the loop tick counter, and the pool paths guard. The counter is
/// read before `spawn` because `spawn` consumes the governor. Bind the guard for the whole
/// test: dropping it early deletes the pool files while the governor still uses them.
fn governor_with_counter() -> (AutonomicGovernor, Arc<AtomicU64>, FixturePaths) {
    let store: Arc<dyn LocusDrawerStore> =
        Arc::new(InMemoryDrawerStore::new(0, None).expect("store"));
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(Arc::clone(&store), OwnerCredentials::new("governor-stop-test"), 0, 100)
        .expect("open");
    let coord = Arc::new(Mutex::new(coord));

    // Tests in this file run in parallel inside one process, so the PID alone
    // would hand two governors the same pool paths. A per-call counter keeps
    // each test's paths distinct.
    static NEXT_FIXTURE: AtomicUsize = AtomicUsize::new(0);
    let pid = std::process::id();
    let fixture = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
    let pool_dir: PathBuf =
        std::env::temp_dir().join(format!("governor-stop-pool-{pid}-{fixture}"));
    let pool_table: PathBuf =
        std::env::temp_dir().join(format!("governor-stop-table-{pid}-{fixture}.bin"));
    let paths = FixturePaths {
        pool_dir: pool_dir.clone(),
        pool_table: pool_table.clone(),
    };

    let governor = AutonomicGovernor::with_stop_flag_tick_and_pool(
        coord,
        handle,
        Arc::new(AtomicBool::new(false)),
        LONG_BASE_TICK_MS,
        pool_dir,
        pool_table,
    );
    let counter = governor.loop_tick_counter();
    (governor, counter, paths)
}

/// Poll `condition` until it holds or `limit` elapses. Returns whether it held.
fn wait_until(limit: Duration, mut condition: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + limit;
    while Instant::now() < deadline {
        if condition() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    condition()
}

// ──────────────────────────────────────────────────────────────────────────────
// GovernorStop primitive
// ──────────────────────────────────────────────────────────────────────────────

/// A fresh signal is not stopped; `stop()` marks it stopped and it stays stopped.
#[test]
fn governor_stop_starts_unstopped_and_latches() {
    let signal = GovernorStop::new();
    assert!(!signal.is_stopped());
    signal.stop();
    assert!(signal.is_stopped());
    signal.stop();
    assert!(signal.is_stopped());
}

/// `wait_timeout` on an unstopped signal waits the full timeout and returns false.
#[test]
fn wait_timeout_returns_false_when_not_stopped() {
    let signal = GovernorStop::new();
    let started = Instant::now();
    let stopped = signal.wait_timeout(Duration::from_millis(60));
    assert!(!stopped);
    assert!(started.elapsed() >= Duration::from_millis(50));
}

/// `wait_timeout` returns immediately on an already-stopped signal.
#[test]
fn wait_timeout_returns_true_immediately_when_already_stopped() {
    let signal = GovernorStop::new();
    signal.stop();
    let started = Instant::now();
    assert!(signal.wait_timeout(Duration::from_secs(30)));
    assert!(started.elapsed() < EXIT_BOUND);
}

/// `stop()` on another thread wakes a `wait_timeout` that is already sleeping.
#[test]
fn stop_wakes_a_sleeping_waiter() {
    let signal = GovernorStop::new();
    let waiter = signal.clone();
    let started = Instant::now();
    let sleeper = std::thread::spawn(move || waiter.wait_timeout(Duration::from_secs(30)));
    std::thread::sleep(Duration::from_millis(50));
    signal.stop();
    assert!(sleeper.join().expect("waiter thread"));
    assert!(started.elapsed() < EXIT_BOUND);
}

/// `GovernorStop::from_flag` observes a store made on the shared flag by someone else.
#[test]
fn from_flag_observes_external_store() {
    let flag = Arc::new(AtomicBool::new(false));
    let signal = GovernorStop::from_flag(Arc::clone(&flag));
    assert!(!signal.is_stopped());
    flag.store(true, Ordering::Relaxed);
    assert!(signal.is_stopped());
    assert!(signal.wait_timeout(Duration::from_secs(30)));
}

// ──────────────────────────────────────────────────────────────────────────────
// Governor stop and join
// ──────────────────────────────────────────────────────────────────────────────

/// A stop issued while the loop sleeps ends the loop well inside one base tick.
#[test]
fn stop_ends_run_loop() {
    let _guard = crate::serial::shared();
    let (governor, ticks, _paths) = governor_with_counter();
    let mut thread = governor.spawn().expect("spawn");

    // Wait for the first tick so the loop is parked in its 60 s sleep.
    assert!(
        wait_until(Duration::from_secs(30), || ticks.load(Ordering::Relaxed) >= 1),
        "first tick never completed"
    );

    let started = Instant::now();
    thread.stop();
    thread.join().expect("join");
    assert!(
        started.elapsed() < EXIT_BOUND,
        "loop took {:?} to exit after stop",
        started.elapsed()
    );
}

/// After `join` returns, the governor worker is no longer running.
#[test]
fn stop_leaves_no_worker_running() {
    let _guard = crate::serial::shared();
    let (governor, _ticks, _paths) = governor_with_counter();
    let mut thread = governor.spawn().expect("spawn");
    thread.stop();
    assert!(
        wait_until(EXIT_BOUND, || thread.is_finished()),
        "worker still running after stop"
    );
    thread.join().expect("join");
    assert!(thread.is_finished());
}

/// A second stop and a second join are harmless and report the same outcome.
#[test]
fn second_stop_is_no_op() {
    let _guard = crate::serial::shared();
    let (governor, _ticks, _paths) = governor_with_counter();
    let mut thread = governor.spawn().expect("spawn");
    thread.stop_and_join().expect("first stop_and_join");
    thread.stop();
    thread.stop();
    thread.join().expect("second join");
    thread.stop_and_join().expect("third stop_and_join");
    assert!(thread.is_finished());
}

/// A stop issued inside a tick (from the before-tick hook) lets that tick finish, then the
/// loop exits without starting another tick.
#[test]
fn stop_lets_running_duty_finish() {
    let _guard = crate::serial::shared();
    let (governor, ticks, _paths) = governor_with_counter();
    let hook_calls = Arc::new(AtomicUsize::new(0));
    let stop = governor.stop_signal();

    let hook_calls_in_hook = Arc::clone(&hook_calls);
    let mut thread = governor
        .spawn_with_before_tick(move |_, _| {
            hook_calls_in_hook.fetch_add(1, Ordering::Relaxed);
            stop.stop();
            Ok(())
        })
        .expect("spawn");

    let started = Instant::now();
    thread.join().expect("join");
    assert!(started.elapsed() < EXIT_BOUND);
    assert_eq!(hook_calls.load(Ordering::Relaxed), 1, "hook must run once");
    assert_eq!(ticks.load(Ordering::Relaxed), 1, "the in-flight tick must complete");
}

/// Stopping before the thread runs its loop means no tick fires at all.
#[test]
fn stop_before_run_returns_immediately() {
    let (governor, ticks, _paths) = governor_with_counter();
    governor.stop();
    let mut thread = governor.spawn().expect("spawn");

    let started = Instant::now();
    thread.join().expect("join");
    assert!(started.elapsed() < EXIT_BOUND);
    assert_eq!(ticks.load(Ordering::Relaxed), 0, "no tick may run after a prior stop");
}

/// Dropping a `GovernorThread` signals stop, so the worker exits without a join call.
#[test]
fn drop_signals_stop() {
    let _guard = crate::serial::shared();
    let (governor, _ticks, _paths) = governor_with_counter();
    let stop = governor.stop_signal();
    // The captured sender lives until the worker exits, even if no tick starts.
    // Drop only signals stop, so retain telemetry isolation until it is gone.
    let (worker_alive, worker_exit) = std::sync::mpsc::channel::<()>();
    let thread = governor
        .spawn_with_before_tick(move |_, _| {
            let _ = &worker_alive;
            Ok(())
        })
        .expect("spawn");
    drop(thread);
    assert!(stop.is_stopped());
    assert_eq!(
        worker_exit.recv_timeout(EXIT_BOUND),
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected),
        "worker must exit before telemetry isolation ends"
    );
}
