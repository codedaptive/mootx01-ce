//! Shared constants, the per-estate scratch path and the dreaming-queue seed
//! used by the dream runner tests.

use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy,
    RecallOrigin,
};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;

pub(super) use crate::temp_sqlite_path::temp_sqlite_path;

// ─────────────────────────────────────────────────────────────────────────────
// Shared constants and helpers
// ─────────────────────────────────────────────────────────────────────────────

/// Deterministic epoch-seconds constant used for all cycle calls.
/// No wall-clock in test assertions — the cycle window is bounded by this value.
pub(super) const NOW: f64 = 1_700_000_000.0;

/// The same instant as `NOW`, in epoch milliseconds. The seed helper below
/// passes its clock to Drawer capture and GLK recall, which take milliseconds.
pub(super) const NOW_MILLIS: i64 = 1_700_000_000_000;

/// Fixed dream session id passed to every `run_one_dreaming_cycle_with_after_open` call. The
/// caller mints the id once per run (R-139); a fixed value lets `session_markers.rs` assert
/// the exact marker reason.
pub(super) const SESSION_ID: &str = "0f1e2d3c-4b5a-4697-8877-665544332211";


/// Seed the dreaming queue for a registry so the pending-count gate
/// (`dreaming_queue_pending_count_for_gate`) returns `Some(n > 0)`.
///
/// Mirrors the `seed_dreaming_queue` helper in `autonomic_governor_tests/support.rs:87`:
///   1. Capture two drawers into the estate.
///   2. Fire one external-origin `recall_scored`. The coordinator mounts the
///      dreaming queue on first external recall and enqueues one DreamingItem
///      (pending_count becomes 1).
///
/// `now_millis` is epoch milliseconds, passed deterministically to capture and
/// recall — no wall-clock.
pub(super) fn seed_dreaming_queue(registry: &EstateRegistry, now_millis: i64) {
    let capture_frame = |content: &str| {
        let frame = CaptureFrame::new(
            content,
            CaptureChannel::Typed,
            "dream-test-room",
            LatticeAnchor::udc("000"),
            "dream-runner-test",
            "test-model-v1",
        );
        registry
            .coord
            .lock()
            .unwrap()
            .capture(&registry.default.handle, frame, now_millis)
            .expect("seed capture must succeed");
    };
    capture_frame("dream-seed-alpha");
    capture_frame("dream-seed-beta");

    // External-origin recall triggers the dreaming queue mount and enqueues
    // one DreamingItem (two captured drawer ids ≥ 2 → guard passes).
    let ext_request = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::LocusOnly,
        GLKRecallScoring::Raw,
        50,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::External,
    );
    registry
        .coord
        .lock()
        .unwrap()
        .recall_scored(&registry.default.handle, ext_request, now_millis)
        .expect("seed recall_scored must succeed");
}
