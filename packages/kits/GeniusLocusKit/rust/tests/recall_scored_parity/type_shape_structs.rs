// codechi:test rit
// GROUP A (A-7 to A-10): the scored recall structs carry the fields Swift
// carries.

use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin,
    RecallScoreVector, RecallUnionProfile, RecallWeights,
};
use locus_kit::filter::RecallFrame;

use super::support::{cap_frame, open_one, NOW};

// A-7: RecallPlan carries effective_mode, frontier_k, and weights.
#[test]
fn a7_recall_plan_fields() {
    use genius_locus_kit::recall::RecallPlan;
    let plan = RecallPlan {
        effective_mode: GLKRecallMode::Hybrid,
        frontier_k: 64,
        weights: RecallWeights::UNIFORM,
    };
    assert_eq!(plan.effective_mode, GLKRecallMode::Hybrid);
    assert_eq!(plan.frontier_k, 64);
    assert!((plan.weights.locus - 0.25).abs() < 1e-6);
}

// A-8: GLKRecallRequest::new requires all five control parameters explicitly.
// No defaults — every caller names mode, scoring, limit, fallback, and origin.
#[test]
fn a8_glk_recall_request_explicit_params() {
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![]),
        GLKRecallMode::Hybrid,
        GLKRecallScoring::MatrixAware,
        12,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    );
    assert_eq!(req.mode,     GLKRecallMode::Hybrid);
    assert_eq!(req.scoring,  GLKRecallScoring::MatrixAware);
    assert_eq!(req.limit,    12);
    assert_eq!(req.fallback, RecallFallbackPolicy::FailClosed);
    assert!(req.query_text.is_none());
    assert!(matches!(req.origin, RecallOrigin::Internal));
}

// A-8b: optional builders (with_query_text, with_trace_limit, with_recall_shape) update
// their fields; the constructor sets the rest.
#[test]
fn a8b_glk_recall_request_optional_builders() {
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![]),
        GLKRecallMode::LocusOnly,
        GLKRecallScoring::Raw,
        5,
        RecallFallbackPolicy::AllowDegraded,
        RecallOrigin::Internal,
    )
    .with_query_text("carbon chemistry");
    assert_eq!(req.mode,    GLKRecallMode::LocusOnly);
    assert_eq!(req.scoring, GLKRecallScoring::Raw);
    assert_eq!(req.limit,   5);
    assert_eq!(req.fallback, RecallFallbackPolicy::AllowDegraded);
    assert_eq!(req.query_text.as_deref(), Some("carbon chemistry"));
}

// A-9: GLKRecallResult.drawers() returns only hits that have a non-None drawer.
#[test]
fn a9_glk_recall_result_drawers_filters_none() {
    use genius_locus_kit::recall::{RecallHit, RecallPlan};

    let plan = RecallPlan {
        effective_mode: GLKRecallMode::LocusOnly,
        frontier_k: 64,
        weights: RecallWeights::UNIFORM,
    };
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![]),
        GLKRecallMode::LocusOnly,
        GLKRecallScoring::MatrixAware,
        12,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    );

    let (coord, handle) = open_one();
    let drawer = coord.capture(&handle, cap_frame("a hydrated drawer", "study"), NOW).unwrap();
    let drawer_id = drawer.id.clone();
    // Construct two hits: one with a drawer and one without.
    let hits = vec![
        RecallHit {
            id: drawer_id.clone(),
            drawer: Some(drawer),
            sources: vec![],
            score: RecallScoreVector::ZERO,
            explanation: vec![],
            span_hit: None,
        },
        RecallHit {
            id: "b".to_string(),
            drawer: None,
            sources: vec![],
            score: RecallScoreVector::ZERO,
            explanation: vec![],
            span_hit: None,
        },
    ];
    let result = genius_locus_kit::recall::GLKRecallResult {
        request: req,
        plan,
        union_profile: None,
        withheld_by_sensitivity: 0,
        // A-9 is a structural parity test — dense_lane_status is None for
        // a hand-constructed result (no lane was run).
        dense_lane_status: None,
        // No lane was run — degraded_stages is empty per contract.
        degraded_stages: vec![],
        lane_ranks: std::collections::HashMap::new(),
        query_lattice_anchor: None,
        cross_encoder: None,
        route: None,
        hits,
    };
    assert_eq!(result.drawers().len(), 1);
    assert_eq!(result.drawers()[0].id, drawer_id);
}

// A-10: RecallUnionProfile::ZERO has all fields at 0.0.
// Mirrors Swift RecallUnionProfile zero-init guard in compute(from:).
#[test]
fn a10_recall_union_profile_zero_constant() {
    let z = RecallUnionProfile::ZERO;
    assert_eq!(z.locus_sharpness,   0.0);
    assert_eq!(z.bm25_sharpness,    0.0);
    assert_eq!(z.vector_sharpness,  0.0);
    assert_eq!(z.signal_agreement,  0.0);
    assert_eq!(z.redundancy,        0.0);
    assert_eq!(z.matrix_coherence,  0.0);
}
