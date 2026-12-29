// codechi:test rit
//! After a governor tick, recall reads a live `preference` column.

use std::time::{Duration, UNIX_EPOCH};

use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin,
};
use locus_kit::filter::{Filter, RecallFrame};

use super::support::{
    capture, mark_used, recall_writing_traces, recall_writing_traces_at, NOW, SINCE_FLOOR,
};
use crate::hermetic_governor::hermetic_governor;

// ── End-to-end: the recall column is populated (proves registration) ──────────

/// After the producer tick scans an estate with recall-trace reward history, a
/// unionBest+matrixAware recall reads a NON-ZERO `preference` column for an
/// endorsed drawer. This proves the duty registers the store on the coordinator
/// (the recall path reads `preference_store(handle)`).
#[test]
fn recall_reads_live_preference_column() {
    let registry = EstateRegistry::new_inmemory();
    let endorsed = capture(&registry, "endorsed hub memory");
    let _ = capture(&registry, "dismissed spoke one");
    let _ = capture(&registry, "dismissed spoke two");
    // Seed reward history: surface all, the user picks the endorsed drawer.
    recall_writing_traces(&registry, 50);
    mark_used(&registry, &endorsed);

    // Drive the producer via a governor tick (cadence 0 → fires now).
    let (_scratch, mut governor) = hermetic_governor(&registry);
    governor.set_preference_cadence_ms(0);
    let report = governor.tick(UNIX_EPOCH + Duration::from_millis(NOW as u64));
    assert!(report.preference_fired, "producer must fire");

    // The producer registered the store on the shared coordinator — recall it.
    let coord = registry.coord.lock().unwrap();
    let h = &registry.default.handle;
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::MatrixAware,
        50,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    );
    let result = coord.recall_scored(h, req, NOW + 10).expect("recall");

    let endorsed_hit = result
        .hits
        .iter()
        .find(|hit| hit.id == endorsed)
        .expect("the endorsed drawer must be recalled");
    assert!(
        endorsed_hit.score.preference > 0.0,
        "the preference column must be live (non-zero) for the endorsed drawer after the producer ran"
    );
}

/// The governor's trace window ends at the tick's full millisecond
/// (LOCUSKIT_SPEC I-7): traces recalled at NOW + 500 ms are
/// read by a tick at NOW + 900 ms, in the same second. A bound floored to the
/// second (`...:20.000Z`) would leave them out and register no preference.
#[test]
fn a_tick_reads_traces_recalled_earlier_in_its_own_second() {
    let registry = EstateRegistry::new_inmemory();
    let endorsed = capture(&registry, "endorsed hub memory");
    let _ = capture(&registry, "dismissed spoke one");
    let _ = capture(&registry, "dismissed spoke two");
    recall_writing_traces_at(&registry, 50, NOW + 500);
    {
        let coord = registry.coord.lock().unwrap();
        let marked = coord
            .mark_recall_used(&registry.default.handle, &endorsed, SINCE_FLOOR, "2023-11-14T22:13:20.900Z")
            .expect("mark_recall_used");
        assert!(marked > 0, "the endorsed drawer's traces at NOW + 500 ms must be marked");
    }

    let (_scratch, mut governor) = hermetic_governor(&registry);
    governor.set_preference_cadence_ms(0);
    let report = governor.tick(UNIX_EPOCH + Duration::from_millis(NOW as u64 + 900));
    assert!(report.preference_fired, "producer must fire");

    let coord = registry.coord.lock().unwrap();
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::MatrixAware,
        50,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    );
    let result = coord.recall_scored(&registry.default.handle, req, NOW + 1_000).expect("recall");
    let hit = result.hits.iter().find(|hit| hit.id == endorsed).expect("the endorsed drawer must be recalled");
    assert!(hit.score.preference > 0.0,
        "the tick must read the traces recalled earlier in its own second and register the preference");
}
