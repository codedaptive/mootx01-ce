// codechi:test rit
// --- GLKRecallRequest.frontier_k per-call override ---

use genius_locus_kit::recall::RecallShape;

#[test]
fn glk_recall_request_frontier_k_defaults_to_none() {
    use genius_locus_kit::recall::{
        GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin,
    };
    use locus_kit::filter::RecallFrame;

    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![]),
        GLKRecallMode::LocusOnly,
        GLKRecallScoring::Raw,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    );
    assert!(req.frontier_k.is_none());
}

#[test]
fn with_frontier_k_stores_midpoint_value() {
    use genius_locus_kit::recall::{
        GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin,
    };
    use locus_kit::filter::RecallFrame;

    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![]),
        GLKRecallMode::LocusOnly,
        GLKRecallScoring::Raw,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
    .with_frontier_k(128);
    // 128 is the midpoint of [64, 256] — no clamping applied by the builder.
    assert_eq!(req.frontier_k, Some(128));
}

#[test]
fn frontier_k_out_of_range_is_clamped_by_effective_frontier_k() {
    // The coordinator applies RecallShape::effective_frontier_k semantics to the
    // request-level override. Verify the clamp contract via the shape helper,
    // which encodes the same [FRONTIER_K_FLOOR, FRONTIER_K_CEILING] bounds.
    let below_floor = RecallShape::new(std::collections::HashMap::new(), Some(1));
    assert_eq!(
        below_floor.effective_frontier_k(100),
        RecallShape::FRONTIER_K_FLOOR
    );

    let above_ceiling = RecallShape::new(std::collections::HashMap::new(), Some(9999));
    assert_eq!(
        above_ceiling.effective_frontier_k(100),
        RecallShape::FRONTIER_K_CEILING
    );

    let midpoint = RecallShape::new(std::collections::HashMap::new(), Some(128));
    assert_eq!(midpoint.effective_frontier_k(100), 128);
}
