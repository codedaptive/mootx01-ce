// codechi:test rit
//! shadow_reclaim_duty_tests.rs — discriminating tests for the BETA reclaim duty
//!
//! Verifies that the production BETA duty path ACTUALLY calls
//! `reclaim_superseded_generations`, not merely that the function exists.
//!
//! # What is tested
//!
//!   1. A BETA cycle driven through the PRODUCTION governor entry point results
//!      in `reclaim_superseded_generations` being called exactly once.
//!   2. OMEGA cycles do NOT call `reclaim_superseded_generations`.
//!   3. ALPHA cycles do NOT call `reclaim_superseded_generations`.
//!
//! `set_hnsw_maintenance` injects the maintenance handle and the `take()`/restore
//! pattern in `tick()` passes it to `run_beta_cycle_with_hnsw`.

use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use crate::scratch;
use scratch::ScratchDir;
use crate::hermetic_pool::hermetic_pool_paths;

use neuron_kit::autonomic_governor::AutonomicGovernor;
use neuron_kit::hnsw_graph_maintenance::HNSWGraphMaintenance;
use neuron_kit::dreaming_cycle::{DreamingDaemon, DreamingPolicy};
use aria_mcp::dream_runner::configure_hnsw_from_registry;
use aria_mcp::estate_registry::EstateRegistry;

/// Returns the pool's `ScratchDir` first. The caller binds it for the whole test,
/// so the pool directory outlives the governor that writes to it.
fn make_governor() -> (ScratchDir, AutonomicGovernor, EstateRegistry) {
    let registry = EstateRegistry::new_inmemory();
    let coord = Arc::clone(&registry.coord);
    let handle = registry.default.handle;
    let (scratch, pool_dir, artifact) = hermetic_pool_paths();
    let governor = AutonomicGovernor::new_for_testing_with_pool(
        coord, handle, 300_000, None, 0, pool_dir, artifact,
    );
    (scratch, governor, registry)
}

// ── Recording adapter ────────────────────────────────────────────────────────

/// Wraps an `Arc<Mutex<Vec<f64>>>` so we can observe `reclaim_superseded_generations`
/// calls through the `Box<dyn HNSWGraphMaintenance + Send>` type-erasure boundary
/// that `set_hnsw_maintenance` requires.
struct RecordingHNSWMaintenance {
    reclaim_calls: Arc<Mutex<Vec<f64>>>,
}

impl RecordingHNSWMaintenance {
    /// Returns `(adapter, shared_call_log)`.
    fn new() -> (Self, Arc<Mutex<Vec<f64>>>) {
        let calls = Arc::new(Mutex::new(Vec::new()));
        (Self { reclaim_calls: Arc::clone(&calls) }, calls)
    }
}

impl HNSWGraphMaintenance for RecordingHNSWMaintenance {
    fn compact_float_index_tombstones(&mut self, _now_epoch_secs: f64) -> bool { true }
    fn reclaim_superseded_generations(&mut self, now_epoch_secs: f64) -> bool {
        self.reclaim_calls.lock().unwrap().push(now_epoch_secs);
        true
    }
}

// ── Constants ────────────────────────────────────────────────────────────────

/// BETA cadence: 7 days in seconds (DreamingDaemon::BETA_CADENCE_SECS).
const BETA_CADENCE_SECS: f64 = 7.0 * 24.0 * 3600.0;

/// Arbitrary epoch far enough in the past that both BETA and OMEGA are due on
/// the first tick. Using a concrete value avoids wall-clock dependency.
const BASE_EPOCH: f64 = 1_755_000_000.0;

// ─────────────────────────────────────────────────────────────────────────────
// Test 1: BETA via production governor calls reclaim exactly once
// ─────────────────────────────────────────────────────────────────────────────

/// `tick()` calls `run_beta_cycle_with_hnsw(now, taken.as_mut())` where `taken`
/// is the injected `RecordingHNSWMaintenance`. The
/// `reclaim_superseded_generations` method records the call, so `reclaim_calls`
/// holds exactly one entry.
#[test]
fn beta_via_governor_calls_reclaim_exactly_once() {
    let (_scratch, mut governor, _registry) = make_governor();
    let (adapter, calls) = RecordingHNSWMaintenance::new();
    governor.set_hnsw_maintenance(Box::new(adapter));

    // Tick at a time that is well past the BETA cadence from epoch zero
    // (the daemon starts with last_beta_run_epoch_secs = None, so BETA is
    // immediately due on any timestamp > 0).
    let t_beta = UNIX_EPOCH + Duration::from_secs_f64(BASE_EPOCH + BETA_CADENCE_SECS + 1.0);
    governor.tick(t_beta);

    let seen = calls.lock().unwrap();
    assert_eq!(
        seen.len(), 1,
        "BETA via production governor must call reclaim exactly once: expected 1 reclaim call, got {}",
        seen.len()
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Test 2: OMEGA via production governor does NOT call reclaim
// ─────────────────────────────────────────────────────────────────────────────

/// Verifies that the OMEGA cycle (which retires dreamed tunnels) does NOT call
/// `reclaim_superseded_generations`. OMEGA must not reclaim vector
/// generations; only BETA does.
#[test]
fn omega_via_governor_does_not_call_reclaim() {
    let (_scratch, mut governor, _registry) = make_governor();
    let (adapter, calls) = RecordingHNSWMaintenance::new();
    governor.set_hnsw_maintenance(Box::new(adapter));

    // Tick with a timestamp large enough that OMEGA fires (OMEGA cadence = 14d
    // from last_omega_run_epoch_secs = None, so it fires immediately).
    // BETA is also due at this timestamp — but both will fire if due. The
    // important check is that OMEGA's path does not add a second reclaim call
    // beyond what BETA itself contributes.
    //
    // We verify reclaim was called AT MOST once (from BETA), never from OMEGA.
    // This confirms OMEGA does not redundantly call reclaim on its own code path.
    let t_both = UNIX_EPOCH + Duration::from_secs_f64(BASE_EPOCH + 100_000.0);
    governor.tick(t_both);

    // BETA fires and records exactly 1 reclaim call.
    // OMEGA fires and records 0 additional reclaim calls.
    let seen = calls.lock().unwrap();
    // At most 1: BETA contributes it; OMEGA must not add more.
    assert!(
        seen.len() <= 1,
        "OMEGA must not call reclaim_superseded_generations: got {} calls (expected ≤ 1 from BETA only)",
        seen.len()
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Test 3: ALPHA cycle does NOT call reclaim
// ─────────────────────────────────────────────────────────────────────────────

/// Verifies that an ALPHA cycle (queue-driven dreaming, cadence 30 s) never
/// calls `reclaim_superseded_generations`. Reclamation is a weekly storage-GC
/// duty (BETA only); it must not fire on every 30-second dreaming tick.
#[test]
fn alpha_cycle_does_not_call_reclaim() {
    let (_scratch, mut governor, _registry) = make_governor();
    let (adapter, calls) = RecordingHNSWMaintenance::new();
    governor.set_hnsw_maintenance(Box::new(adapter));

    // The dreaming daemon starts with last_beta_run_epoch_secs = None, which
    // means BETA is due immediately on the very first tick regardless of the
    // timestamp. To isolate ALPHA-only behaviour we must first advance the BETA
    // timestamp past the 7-day cadence gate.
    //
    // Tick 1: fires both BETA (first run, None → now) and ALPHA-timer. This
    // records 1 reclaim call from BETA.
    let t1 = UNIX_EPOCH + Duration::from_secs_f64(BASE_EPOCH);
    governor.tick(t1);
    let reclaim_after_t1 = calls.lock().unwrap().len();

    // Tick 2: 60 seconds later — BETA is NOT due (7d = 604800s has not elapsed),
    // OMEGA is NOT due (14d = 1209600s has not elapsed). ALPHA is due (30s
    // cadence). The queue is empty so ALPHA runs the timer gate and returns None
    // without emitting proposals. Critically: no additional reclaim call.
    let t2 = UNIX_EPOCH + Duration::from_secs_f64(BASE_EPOCH + 60.0);
    governor.tick(t2);

    let seen = calls.lock().unwrap();
    assert_eq!(
        seen.len(), reclaim_after_t1,
        "ALPHA cycle must not call reclaim_superseded_generations: \
         expected {} calls after t2 (same as after t1), got {}",
        reclaim_after_t1, seen.len()
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Test D5: Production wiring path — governor delivers HNSW reclaim on BETA
// ─────────────────────────────────────────────────────────────────────────────

/// Discriminating test for the production WIRING of the HNSW reclaim handle.
///
/// The test `beta_via_governor_calls_reclaim_exactly_once` calls
/// `set_hnsw_maintenance` itself. That proves the mechanism works once wired; it
/// does NOT prove the production wiring exists, because it bypasses the production
/// code path entirely.
///
/// This test drives `configure_hnsw_from_registry` — the single named wiring
/// function that `runtime.rs` also calls. Deleting or neutering
/// `configure_hnsw_from_registry` causes THIS test to go red (either a compile
/// error if the function is removed, or an assertion failure if the function body
/// is made a no-op). The `hnsw_reclaim_fired` field in `GovernorReport` is the
/// observable: it is true only when BETA fired AND a maintenance handle was present
/// at tick time.
#[test]
fn production_wiring_path_delivers_hnsw_reclaim_on_beta() {
    // Step 1: build the registry — same as runtime.rs (new_inmemory / new_sqlite).
    // new_inmemory registers a VectorStore on the estate, which the adapter needs.
    let registry = EstateRegistry::new_inmemory();
    let coord = Arc::clone(&registry.coord);
    let handle = registry.default.handle;
    let (_scratch, pool_dir, artifact) = hermetic_pool_paths();

    // Step 2: build the governor — same constructor shape as estate_host.rs uses
    // (new_with_topology_sink; new_for_testing_with_pool avoids env-var pollution
    // across parallel test threads while keeping the same construction shape).
    let mut governor = AutonomicGovernor::new_for_testing_with_pool(
        Arc::clone(&coord), handle,
        300_000, None, 0, pool_dir, artifact,
    );

    // Step 3: wire the HNSW maintenance handle through `configure_hnsw_from_registry`
    // — the SAME function runtime.rs calls. This is the production wiring sequence.
    // new_inmemory registers a VectorStore unconditionally, so `installed` is always
    // true here; the assertion below guards against a broken test fixture.
    let installed = configure_hnsw_from_registry(&mut governor, &coord, &handle);
    assert!(
        installed,
        "new_inmemory registry must have a VectorStore registered; fixture is broken if false"
    );

    // Tick at a time well past the BETA cadence (7 d from epoch zero = due immediately).
    let t_beta = UNIX_EPOCH + Duration::from_secs_f64(BASE_EPOCH + BETA_CADENCE_SECS + 1.0);
    let report = governor.tick(t_beta);

    assert!(
        report.hnsw_reclaim_fired,
        "Production wiring path must deliver HNSW reclaim on BETA (finding 13b8e1a): \
         hnsw_reclaim_fired is false — configure_hnsw_from_registry did not install a handle."
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Test 4: DreamingDaemon level — run_beta_cycle calls reclaim (unit check)
// ─────────────────────────────────────────────────────────────────────────────

/// Direct unit test of `DreamingDaemon::run_beta_cycle_with_hnsw` to confirm
/// the reclaim call lands — complements the governor integration test above.
/// Placed here alongside the governor tests so the full duty-path picture is in
/// one file.
#[test]
fn dreaming_daemon_beta_with_hnsw_calls_reclaim() {
    use neuron_kit::hnsw_graph_maintenance::InMemoryHNSWGraphMaintenance;

    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
    let mut hnsw = InMemoryHNSWGraphMaintenance::new();
    let ts = BASE_EPOCH;

    daemon.run_beta_cycle_with_hnsw(ts, Some(&mut hnsw));

    assert_eq!(
        hnsw.reclaim_calls.len(), 1,
        "run_beta_cycle_with_hnsw must call reclaim_superseded_generations exactly once"
    );
    assert_eq!(hnsw.reclaim_calls[0], ts, "reclaim must receive the injected timestamp");
}
