// codechi:test rit
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::{Duration, UNIX_EPOCH};

use crate::scratch;
use scratch::ScratchDir;

use neuron_kit::autonomic_governor::AutonomicGovernor;
use aria_mcp::estate_registry::EstateRegistry;

use crate::hermetic_pool::hermetic_pool_paths;

/// Build a governor with a caller-supplied stop flag and an explicit base tick
/// (for the run_loop test). The tick is passed directly rather than via
/// `MOOTX01_BRAIN_TICK_MS`, so this helper never sets a process-global env var
/// that would race sibling tests constructing governors in parallel. The pool
/// reducer targets a private temp dir. The pool's
/// `ScratchDir` is returned first and the caller binds it for the whole test.
fn make_governor_with_flag(
    flag: Arc<AtomicBool>,
    base_tick_ms: u64,
) -> (ScratchDir, AutonomicGovernor) {
    let registry = EstateRegistry::new_inmemory();
    let coord = Arc::clone(&registry.coord);
    let handle = registry.default.handle;
    let (scratch, pool_dir, artifact) = hermetic_pool_paths();
    let governor = AutonomicGovernor::with_stop_flag_tick_and_pool(
        coord, handle, flag, base_tick_ms, pool_dir, artifact,
    );
    (scratch, governor)
}

// MARK: - §3 Stop flag

/// AG-7: stop() sets the flag; run_loop exits promptly.
/// Uses a background thread with a short tick (1 ms), waits for its first clock
/// read, then sets the flag. The completion channel bounds a broken loop.
#[test]
fn ag7_stop_flag_exits_run_loop() {
    let stop_flag = Arc::new(AtomicBool::new(false));
    let flag_clone = Arc::clone(&stop_flag);

    // Use a 1 ms tick so the loop spins fast enough to see the stop flag
    // without a meaningful wall-clock delay in CI. The tick is passed directly
    // (no process-global MOOTX01_BRAIN_TICK_MS env var) so this test cannot
    // leak a 1 ms tick into sibling governor-construction tests running in
    // parallel.
    let (_scratch, governor) = make_governor_with_flag(Arc::clone(&stop_flag), 1);
    let (started_tx, started_rx) = std::sync::mpsc::channel();
    let (finished_tx, finished_rx) = std::sync::mpsc::channel();
    let mut governor = governor.with_clock(Arc::new(move || {
        let _ = started_tx.send(());
        UNIX_EPOCH + Duration::from_secs(1_000_000)
    }));
    let handle = std::thread::spawn(move || {
        governor.run_loop();
        finished_tx.send(()).unwrap();
    });

    started_rx.recv_timeout(Duration::from_secs(15)).expect("run_loop must start its first tick");
    flag_clone.store(true, Ordering::Relaxed);
    finished_rx.recv_timeout(Duration::from_secs(15)).expect("run_loop must observe the stop flag");
    let joined = handle.join();
    assert!(joined.is_ok(), "AutonomicGovernor thread must exit cleanly after stop()");
}
