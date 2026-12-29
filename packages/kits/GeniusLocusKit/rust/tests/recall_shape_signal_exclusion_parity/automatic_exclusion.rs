// codechi:test rit
// (e) and (f) COL-1 Part C: columns the coordinator excludes on its own.

use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin, RecallShape,
};
use locus_kit::filter::RecallFrame;

use super::two_drawer_estate;
use super::support::{matrix_req, shape, NOW};

// MARK: - (e) COL-1 Part C: empty-store columns are excluded automatically

/// On an estate with no MatrixTier, no GraphCache and no PreferenceStore the
/// five cold-path columns carry no measurement, so the coordinator excludes
/// fieldFit, matrix, graph and preference automatically and redistributes
/// their budget. Two assertions, both mutation controls against the pre-COL-1
/// order (zero columns kept their budget):
///   1. a None shape is BYTE-IDENTICAL to a shape that excludes exactly those
///      four columns explicitly (the automatic rule and the explicit rule are
///      the same arithmetic);
///   2. the top hit's final exceeds any value the pre-COL-1 order could
///      produce. The top hit is a locus-only candidate (no query text: bm25,
///      Hamming and dense lanes are dark; no caches: cold columns zero), so
///      pre-COL-1 its final was `weights.locus × 1.0 + agreement`, and
///      `RecallWeights::adaptive` caps locus at 0.3/1.2 = 0.25 while the
///      agreement bonus caps at 0.05: at most 0.30. With the four empty
///      columns' budget redistributed onto locus the same hit reads 0.42
///      (0.4237931 measured, identical on both ports).
#[test]
fn absent_columns_are_excluded_automatically() {
    let (coord, h) = two_drawer_estate();
    let neutral = coord.recall_scored(&h, matrix_req(None), NOW + 10).expect("neutral");
    let explicit = coord
        .recall_scored(
            &h,
            matrix_req(Some(shape(&[
                (RecallShape::SIGNAL_FIELD_FIT, 0.0),
                (RecallShape::SIGNAL_MATRIX, 0.0),
                (RecallShape::SIGNAL_GRAPH, 0.0),
                (RecallShape::SIGNAL_PREFERENCE, 0.0),
            ]))),
            NOW + 11,
        )
        .expect("explicit");
    let f_a: Vec<f32> = neutral.hits.iter().map(|x| x.score.final_score).collect();
    let f_b: Vec<f32> = explicit.hits.iter().map(|x| x.score.final_score).collect();
    assert!(!f_a.is_empty());
    assert_eq!(f_a, f_b, "automatic exclusion must equal explicit exclusion byte for byte");
    let top = f_a.iter().cloned().fold(f32::MIN, f32::max);
    assert!(
        top > 0.30,
        "top final must exceed the pre-COL-1 ceiling 0.25 + 0.05 (redistribution lifts it to ~0.42); got {top}"
    );
}

// MARK: - (f) COL-1 Part C: the locus column is excluded for text queries

/// The locus column is the candidate's rank in the frame's eventTime DESC slice.
/// With query text it measures recency, not relevance, so the coordinator
/// excludes it automatically: a None shape is byte-identical to an explicit
/// `signal:locus` = 0 shape. Without query text the recency rank is the
/// requested ordering and the column stays: None differs from the explicit
/// exclusion. The second half is the mutation control (pre-COL-1 the first
/// pair also differed).
#[test]
fn locus_column_is_excluded_for_text_queries_only() {
    let (coord, h) = two_drawer_estate();
    let text_req = |shape: Option<RecallShape>| {
        let mut r = GLKRecallRequest::new(
            RecallFrame::new(vec![]),
            GLKRecallMode::UnionBest,
            GLKRecallScoring::MatrixAware,
            10,
            RecallFallbackPolicy::FailClosed,
            RecallOrigin::Internal,
        )
        .with_query_text("alpha content");
        if let Some(s) = shape {
            r = r.with_recall_shape(s);
        }
        r
    };
    let a = coord.recall_scored(&h, text_req(None), NOW + 10).expect("text neutral");
    let b = coord
        .recall_scored(&h, text_req(Some(shape(&[(RecallShape::SIGNAL_LOCUS, 0.0)]))), NOW + 11)
        .expect("text explicit");
    let fa: Vec<f32> = a.hits.iter().map(|x| x.score.final_score).collect();
    let fb: Vec<f32> = b.hits.iter().map(|x| x.score.final_score).collect();
    assert!(!fa.is_empty());
    assert_eq!(fa, fb, "text query: automatic locus exclusion must equal explicit exclusion");

    let c = coord.recall_scored(&h, matrix_req(None), NOW + 12).expect("browse neutral");
    let d = coord
        .recall_scored(&h, matrix_req(Some(shape(&[(RecallShape::SIGNAL_LOCUS, 0.0)]))), NOW + 13)
        .expect("browse explicit");
    let fc: Vec<f32> = c.hits.iter().map(|x| x.score.final_score).collect();
    let fd: Vec<f32> = d.hits.iter().map(|x| x.score.final_score).collect();
    assert_ne!(fc, fd, "structured browse: the locus recency rank must stay in the score");
}
