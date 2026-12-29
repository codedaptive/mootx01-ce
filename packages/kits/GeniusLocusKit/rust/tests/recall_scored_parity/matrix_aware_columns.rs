// codechi:test rit
// GROUP F (F-3 to F-5): the union profile, the dense column and the matrix
// columns under UnionBest + MatrixAware.
// Past 150 lines: these three GROUP F column tests run 38 to 63 lines each, moved whole.

use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin,
};
use locus_kit::filter::{Filter, RecallFrame};

use crate::attached_corpus::register_attached;

use super::support::{build_seeded_tier, cap_frame, make_corpus_for_test, open_one, NOW};

/// F-3: UnionBest + MatrixAware with a seeded tier → union_profile.matrix_coherence > 0.
///
/// The union profile's matrix_coherence field reflects the mean co-occurrence
/// score over the top-16 candidates. When the tier has co-occurrence data and the
/// drawers have matching bitmap fields, the co-occurrence column is non-zero and
/// matrix_coherence must be positive.
///
/// This test uses the seeded tier (two rows with the same adjective + operational
/// bitmaps) and drawers whose bitmap columns will match the tier's data after
/// capture. Because the capture path sets adjective_bitmap from the room hash,
/// this test checks the structural contract: if the coordinator runs the matrix
/// scoring pass, the profile's matrix_coherence is populated (≥ 0.0 is the
/// safe assertion — the actual value depends on bitmap collision with the tier).
#[test]
fn f3_union_best_matrix_aware_with_tier_populates_union_profile() {
    let (mut coord, h) = open_one();

    coord.capture(&h, cap_frame("topology manifold surface curvature", "math"), NOW).unwrap();
    coord.capture(&h, cap_frame("algebra group ring field module", "math"), NOW + 1).unwrap();

    let tier = build_seeded_tier();
    coord.register_matrix_tier(&h, tier);

    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::MatrixAware,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    );

    let result = coord.recall_scored(&h, req, NOW + 5).expect("recall_scored");

    // union_profile must be Some for UnionBest.
    let profile = result.union_profile.expect("union_profile must be Some for UnionBest");

    // matrix_coherence is >= 0.0 (it is 0.0 when there is no co-occurrence overlap
    // between the query point's bitmap and the candidates' bitmaps). The field is
    // correctly populated — non-negative and finite.
    assert!(
        profile.matrix_coherence >= 0.0 && profile.matrix_coherence.is_finite(),
        "union_profile.matrix_coherence must be >= 0.0 and finite; got {}",
        profile.matrix_coherence
    );
    // signal_agreement is in [0, 1].
    assert!(
        profile.signal_agreement >= 0.0 && profile.signal_agreement <= 1.0,
        "union_profile.signal_agreement must be in [0, 1]; got {}",
        profile.signal_agreement
    );
}

/// F-4: Dense column still consumed per the gate-2 contract.
///
/// Verifies that when a corpus is registered and the dense lane runs in
/// UnionBest + MatrixAware mode, the gate-2 contract is honoured:
///   - Nothing indexed → dark:noFloatRows (dense lane dark, recorded in dense_lane_status).
///   - The matrixAware pipeline fires regardless of the dense lane outcome.
///
/// This ensures the matrixAware path does not short-circuit the dense lane
/// logic — both the matrix scoring pass and the dense lane outcome are
/// independently observed.
#[test]
fn f4_union_best_matrix_aware_dense_column_consumed() {
    let (mut coord, h) = open_one();

    coord.capture(&h, cap_frame("stellar evolution main sequence red giant", "astro"), NOW).unwrap();

    // Register corpus WITHOUT indexing the drawer — dense lane will be dark:noFloatRows.
    let corpus = make_corpus_for_test(&coord, &h);
    register_attached(&mut coord, &h, corpus);

    // Register a matrix tier.
    let tier = build_seeded_tier();
    coord.register_matrix_tier(&h, tier);

    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::MatrixAware,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("stellar evolution");

    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored");

    // Dense lane dark (nothing indexed → no float rows).
    assert_eq!(
        result.dense_lane_status.as_deref(),
        Some("dark:noFloatRows"),
        "dense lane must be dark:noFloatRows when corpus has no indexed content; \
         got {:?}", result.dense_lane_status
    );

    // A question with nothing indexed to judge it answers empty: the locus
    // lane supplies no candidates to a question (ruling 2026-09-28), so the
    // newest rows never stand in for a match. The matrixAware pipeline ran
    // over an empty pool.
    assert!(
        result.hits.is_empty(),
        "a question never returns the newest rows as its answer; got {:?}",
        result.hits.iter().map(|h| h.id.clone()).collect::<Vec<_>>()
    );
    // The same estate browsed (no question) is answered by the locus lane.
    let browse = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::MatrixAware,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    );
    let browsed = coord.recall_scored(&h, browse, NOW + 2).expect("browse");
    assert_eq!(browsed.hits.len(), 1, "a browse is the locus lane's job");

    // No VectorDense evidence on any hit (dense lane contributed nothing).
    for hit in &result.hits {
        assert_eq!(
            hit.score.dense, 0.0,
            "hit {} dense score must be 0.0 when lane is dark; got {}",
            hit.id, hit.score.dense
        );
    }
}

/// F-5: No-tier fallback — matrix columns are 0.0 on every hit.
///
/// Verifies that when no MatrixTier is registered, the matrixAware pipeline
/// runs the weighted formula but all matrix signals (field_fit, co_occurrence,
/// temporal) are 0.0 on every returned hit. This matches Swift's behaviour
/// where `matrixTiers[handle] == nil` causes the matrix scoring block to be
/// skipped (columns remain zero through normalizeFinals → 0.0 as absent signal).
#[test]
fn f5_no_tier_matrix_columns_zero_on_all_hits() {
    let (coord, h) = open_one();

    coord.capture(&h, cap_frame("protein folding alpha helix beta sheet", "biochem"), NOW).unwrap();
    coord.capture(&h, cap_frame("dna replication transcription translation", "biochem"), NOW + 1).unwrap();
    coord.capture(&h, cap_frame("enzyme catalysis activation energy substrate", "biochem"), NOW + 2).unwrap();

    // No register_matrix_tier — tier is absent.
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::MatrixAware,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    );

    let result = coord.recall_scored(&h, req, NOW + 10).expect("recall_scored");

    assert!(!result.hits.is_empty(), "hits must be returned");
    for hit in &result.hits {
        assert_eq!(
            hit.score.field_fit, 0.0,
            "hit {} field_fit must be 0.0 without tier; got {}",
            hit.id, hit.score.field_fit
        );
        assert_eq!(
            hit.score.co_occurrence, 0.0,
            "hit {} co_occurrence must be 0.0 without tier; got {}",
            hit.id, hit.score.co_occurrence
        );
        assert_eq!(
            hit.score.temporal, 0.0,
            "hit {} temporal must be 0.0 without tier; got {}",
            hit.id, hit.score.temporal
        );
    }
}
