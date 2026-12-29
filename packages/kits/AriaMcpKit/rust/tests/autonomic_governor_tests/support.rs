use std::sync::Arc;

use crate::scratch;
use scratch::ScratchDir;
use crate::hermetic_pool::hermetic_pool_paths;

use neuron_kit::autonomic_governor::AutonomicGovernor;
use aria_mcp::estate_registry::EstateRegistry;

// Dreaming-queue seeding imports (pending-count gate).
// Used by seed_dreaming_queue and tests that assert dreaming fires.
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring,
    RecallFallbackPolicy,
    RecallOrigin,
};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;

/// Build an `AutonomicGovernor` wired to a fresh in-memory estate.
///
/// Returns `(scratch, governor, registry)` so tests that want to inspect the live store
/// after a tick can access `registry.default.store`. The 300_000 ms topology and
/// 0 ms pool-reduce cadences mirror `new`'s production defaults; the pool reducer
/// targets a private temp dir so a tick never touches the real user pool.
///
/// Returns the pool's `ScratchDir` first. The caller binds it for the whole test,
/// so the pool directory outlives the governor that writes to it; the tuple
/// pattern drops later bindings first, so the governor is gone before the
/// directory is removed.
pub(super) fn make_governor() -> (ScratchDir, AutonomicGovernor, EstateRegistry) {
    let registry = EstateRegistry::new_inmemory();
    let coord = Arc::clone(&registry.coord);
    let handle = registry.default.handle;
    let (scratch, pool_dir, artifact) = hermetic_pool_paths();
    let governor = AutonomicGovernor::new_for_testing_with_pool(
        coord, handle, 300_000, None, 0, pool_dir, artifact,
    );
    (scratch, governor, registry)
}

// ── Dreaming-queue seed helper ───────────────────────────────────────────────

/// Seed the dreaming queue for a registry so the pending-count gate
/// (`dreaming_queue_pending_count_for_gate`) returns `Some(n > 0)` on the
/// next governor tick.
///
/// The REM-ALPHA gate skips the ALPHA cycle
/// entirely when the estate's dreaming queue is empty or not yet mounted —
/// an idle tick costs nothing. `dreaming_fired` is also set by REM-THETA,
/// which is due on a governor's first tick, so it can be true with no
/// enqueue. Tests that need the ALPHA cycle to run (drain, tunnel writes)
/// must therefore ensure ≥1 pending item is in the queue before the tick.
///
/// Mechanism (mirrors `dreaming_pump_writes_dreamed_tunnels_without_think` in
/// tests/integration/autonomic_governor_dreaming_tests.rs):
///   1. Capture 2 drawers into the estate so recall_scored surfaces ≥2 drawers.
///   2. Fire one external-origin `recall_scored` call. The coordinator mounts
///      the dreaming queue on first use, wraps the 2 drawer ids in a `DreamingItem`,
///      and enqueues it — `pending_count` becomes 1.
///
/// Call this once per tick that should fire dreaming (the tick drains the queue,
/// so each subsequent fire-tick needs a fresh enqueue). Captures are reused
/// across calls on the same registry.
///
/// `now_epoch_i64` is epoch seconds, the governor tick clock. Drawer capture and
/// GLK recall take epoch milliseconds, so the conversion happens at those sinks.
pub(super) fn seed_dreaming_queue(registry: &EstateRegistry, now_epoch_i64: i64) {
    // Units: seconds in, milliseconds out. Multiplying here keeps the seven
    // callers and the governor's SystemTime::from_secs ticks in seconds.
    let now_millis = now_epoch_i64 * 1_000;
    let capture_frame = |content: &str| {
        let frame = CaptureFrame::new(
            content,
            CaptureChannel::Typed,
            "cadence-test-room",
            LatticeAnchor::udc("000"),
            "cadence-test",
            "test-model-v1",
        );
        registry.coord
            .lock()
            .unwrap()
            .capture(&registry.default.handle, frame, now_millis)
            .expect("seed capture must succeed");
    };
    capture_frame("cadence-seed-alpha");
    capture_frame("cadence-seed-beta");

    // External-origin recall: coordinator mounts the dreaming queue and
    // enqueues one DreamingItem with the 2 captured drawer ids, making
    // pending_count = 1 so the pending-count gate passes on the next tick.
    let external_request = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::LocusOnly,
        GLKRecallScoring::Raw,
        50,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::External,
    );
    registry.coord
        .lock()
        .unwrap()
        .recall_scored(&registry.default.handle, external_request, now_millis)
        .expect("seed recall_scored must succeed");
}
