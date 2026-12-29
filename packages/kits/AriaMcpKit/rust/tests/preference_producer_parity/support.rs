//! Shared harness for the preference producer tests: the pinned clock, drawer
//! capture, trace-writing recall, the user's pick, and the store the producer would
//! register.

use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;
use neuron_kit::preference_producer::{
    compute_preference_scores, preference_outcomes, PreferenceCache, PreferenceRecord,
};

// Epoch MILLISECONDS: the `now` params to capture/recall_scored are ms.
// 1_700_000_000_000 ms == 1_700_000_000 s == NOW_ISO. The governor
// tick takes a real SystemTime and derives epoch-SECONDS internally, so its tick
// is built with `from_millis(NOW)` (in `recall_column.rs`) to land on the same instant.
pub(super) const NOW: i64 = 1_700_000_000_000;
// ISO8601 instant of NOW and the epoch-floor `since` of the duty's window, in
// the millisecond form the governor's `recall_window_bound` writes.
pub(super) const NOW_ISO: &str = "2023-11-14T22:13:20.000Z";
pub(super) const SINCE_FLOOR: &str = "0000-01-01T00:00:00Z";

// ── Harness ────────────────────────────────────────────────────────────────────

fn cap_frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "preference",
        LatticeAnchor::udc("0"),
        "preference-tests",
        "test-embed-v1",
    )
}

/// Capture a drawer through the coordinator and return its generated id.
pub(super) fn capture(registry: &EstateRegistry, content: &str) -> String {
    let coord = registry.coord.lock().unwrap();
    coord
        .capture(&registry.default.handle, cap_frame(content), NOW)
        .expect("capture")
        .id
}

/// Run an EXTERNAL recall with a trace budget so the surfaced drawers get
/// recall-trace rows written (the reward-cycle input the producer reads). All
/// trace rows start unused.
pub(super) fn recall_writing_traces(registry: &EstateRegistry, trace_limit: usize) {
    recall_writing_traces_at(registry, trace_limit, NOW);
}

/// `recall_writing_traces` at a chosen recall instant (epoch ms).
pub(super) fn recall_writing_traces_at(registry: &EstateRegistry, trace_limit: usize, now: i64) {
    let coord = registry.coord.lock().unwrap();
    let h = &registry.default.handle;
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::MatrixAware,
        50,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::External,
    )
        .with_trace_limit(trace_limit);
    coord.recall_scored(h, req, now).expect("recall writing traces");
}

/// Mark the picked drawer's trace rows used (the user's pick).
pub(super) fn mark_used(registry: &EstateRegistry, target: &str) {
    let coord = registry.coord.lock().unwrap();
    coord
        .mark_recall_used(&registry.default.handle, target, SINCE_FLOOR, NOW_ISO)
        .expect("mark_recall_used");
}

/// The store the producer WOULD register, built from the same reads + outcome
/// shaping + fitter the duty uses. Used by the pure proofs.
pub(super) fn produced_store(registry: &EstateRegistry) -> (PreferenceCache, Vec<PreferenceRecord>) {
    let coord = registry.coord.lock().unwrap();
    let traces = coord
        .recent_recall_traces(&registry.default.handle, SINCE_FLOOR, NOW_ISO)
        .expect("recent_recall_traces");
    let records = preference_outcomes(&traces);
    let scores = compute_preference_scores(&records, NOW as f64 / 1_000.0).expect("learned_preference");
    (PreferenceCache::new(scores), records)
}
