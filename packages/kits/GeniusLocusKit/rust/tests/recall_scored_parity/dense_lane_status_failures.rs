// codechi:test rit
// GROUP D (D-5, D-6 forced store error, D-7, D-8): the dense lane's forced
// failures and its gating to the unionBest mode.
// Past 150 lines: these four GROUP D failure tests run 24 to 61 lines each, moved whole.

use std::sync::Arc;

use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallEvidencePath, RecallFallbackPolicy,
    RecallOrigin,
};
use locus_kit::filter::{Filter, RecallFrame};

use crate::attached_corpus::register_attached;

use super::support::{cap_frame, make_corpus_for_test, open_one, NOW};

/// D-5: unionBest with forced provider opt-out → dark:providerOptOut.
#[test]
fn d5_union_best_throwing_provider_dense_lane_status_dark_provider_opt_out() {
    let (mut coord, h) = open_one();
    let corpus = make_corpus_for_test(&coord, &h);
    corpus.test_force_float_provider_opt_out();
    register_attached(&mut coord, &h, corpus);

    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::Rrf,
        5,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("provider opt-out test");

    let result = coord.recall_scored(&h, req, NOW).expect("recall_scored");
    assert_eq!(
        result.dense_lane_status.as_deref(),
        Some("dark:providerOptOut"),
        "ThrowingFloatProvider must produce dark:providerOptOut; got {:?}",
        result.dense_lane_status
    );
}

/// D-6: UnionBest with forced storeError — full chain proof.
///
/// Uses the `forced_float_error` seam (enabled via the `test-seams` feature on
/// corpus-kit) to force StoreError on the next float_nearest call. Asserts:
/// 1. dense_lane_status == "dark:storeError"
/// 2. The query survives: result hits are present (locus/BM25/Hamming lanes)
/// 3. No fake .VectorDense evidence appears on any hit
/// 4. dense_lane_dark counter was NOT emitted (telemetry is off by default in
///    this test — emitting is covered by D-2/D-3; we verify the chain rather
///    than the counter here).
///
/// The seam is on the canonical-content engine; no legacy Corpus is opened.
#[test]
fn d6_union_best_forced_store_error_full_chain() {
    let (mut coord, h) = open_one();

    // Capture a drawer so locus / BM25 / Hamming lanes have content to return.
    let drawer = coord
        .capture(
            &h,
            cap_frame("store error chain test content photosynthesis", "store-error-test"),
            NOW,
        )
        .expect("capture");

    // Wire a real corpus and index the drawer so all three non-dense lanes fire.
    let corpus = make_corpus_for_test(&coord, &h);
    assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
    register_attached(&mut coord, &h, Arc::clone(&corpus));

    // Install a forced storeError — the NEXT call to float_nearest will return
    // StoreError and consume this value (single-use, mirrors Swift seam).
    corpus.test_force_float_store_error("forced-store-error-for-d6");

    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::Rrf,
        5,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("photosynthesis store error chain");

    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall must survive storeError");

    // [1] dense_lane_status carries the expected dark reason.
    assert_eq!(
        result.dense_lane_status.as_deref(),
        Some("dark:storeError"),
        "forced storeError must produce dark:storeError; got {:?}",
        result.dense_lane_status
    );

    // [2] Query survived: at least one hit is present (locus/BM25/Hamming lanes active).
    assert!(
        !result.hits.is_empty(),
        "query must survive storeError and return hits from other lanes"
    );

    // [3] No fake .VectorDense evidence appears on any hit — the dense lane
    // proposed nothing. The `dense` column may still carry a value, because
    // the back-fill reads every row's stored whole-record vector and scores
    // it against the query independently of the lane's search (ruling
    // 2026-09-29: a column is measured for every row).
    for hit in &result.hits {
        assert!(
            !hit.sources.contains(&RecallEvidencePath::VectorDense),
            "hit {} must NOT carry VectorDense evidence after storeError; sources: {:?}",
            hit.id,
            hit.sources
        );
    }
}

/// D-7 (mode-gating): Hybrid recall with a registered corpus produces NO dense
/// status and NO VectorDense evidence — the dense lane is UnionBest-only.
///
/// Verifies parity with Swift `recallHybrid` which carries `denseLaneStatus: nil`
/// and never calls floatNearest.
#[test]
fn d7_hybrid_mode_produces_no_dense_status_no_dense_evidence() {
    let (mut coord, h) = open_one();

    let drawer = coord
        .capture(&h, cap_frame("hybrid mode dense gate test photosynthesis", "hybrid-gate"), NOW)
        .expect("capture");

    let corpus = make_corpus_for_test(&coord, &h);
    assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
    register_attached(&mut coord, &h, corpus);

    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::Hybrid,
        GLKRecallScoring::Rrf,
        5,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("hybrid mode dense gate test");

    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored");

    // Hybrid must carry None dense_lane_status (lane not attempted in this mode).
    assert!(
        result.dense_lane_status.is_none(),
        "Hybrid dense_lane_status must be None; got {:?}",
        result.dense_lane_status
    );

    // No hit may carry VectorDense evidence in Hybrid mode.
    for hit in &result.hits {
        assert!(
            !hit.sources.contains(&RecallEvidencePath::VectorDense),
            "Hybrid hit {} must NOT carry VectorDense source; sources: {:?}",
            hit.id,
            hit.sources
        );
        assert_eq!(
            hit.score.dense, 0.0,
            "Hybrid hit {} dense score must be 0.0; got {}",
            hit.id,
            hit.score.dense
        );
    }
}

/// D-8 (mode-gating): CorpusOnly recall with a registered corpus produces NO
/// dense status and NO VectorDense evidence — the dense lane is UnionBest-only.
///
/// Verifies parity with Swift `recallCorpusOnly` which carries `denseLaneStatus: nil`.
#[test]
fn d8_corpus_only_mode_produces_no_dense_status_no_dense_evidence() {
    let (mut coord, h) = open_one();

    let drawer = coord
        .capture(
            &h,
            cap_frame("corpusOnly mode dense gate test photosynthesis", "corpusonly-gate"),
            NOW,
        )
        .expect("capture");

    let corpus = make_corpus_for_test(&coord, &h);
    assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
    register_attached(&mut coord, &h, corpus);

    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::CorpusOnly,
        GLKRecallScoring::Rrf,
        5,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("corpusOnly mode dense gate test");

    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored");

    // CorpusOnly must carry None dense_lane_status (lane not attempted in this mode).
    assert!(
        result.dense_lane_status.is_none(),
        "CorpusOnly dense_lane_status must be None; got {:?}",
        result.dense_lane_status
    );

    // No hit may carry VectorDense evidence in CorpusOnly mode.
    for hit in &result.hits {
        assert!(
            !hit.sources.contains(&RecallEvidencePath::VectorDense),
            "CorpusOnly hit {} must NOT carry VectorDense source; sources: {:?}",
            hit.id,
            hit.sources
        );
        assert_eq!(
            hit.score.dense, 0.0,
            "CorpusOnly hit {} dense score must be 0.0; got {}",
            hit.id,
            hit.score.dense
        );
    }
}
