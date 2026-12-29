// codechi:test rit
// GROUP H (H-1 to H-6): each mode+scoring combo that falls back names its
// fallback as a degraded stage; the implemented combos record none. The
// vector-store-only cases: with no corpus registered, a registered vector
// store does not open the corpus lanes. The no-corpus, no-vector-store cases
// are in no_corpus_parity.rs.

use genius_locus_kit::coordinator::VerbDispatchError;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallLane,
    RecallOrigin,
};
use locus_kit::filter::{Filter, RecallFrame};

use super::open_wired_estate;
use super::support::{cap_frame, entity_request, open_one, vector_store_estate, NOW};

// ---------------------------------------------------------------------------
// GROUP H — Scoring-fallback disposition parity (P1-2)
//
// Each exposed mode+scoring combo whose requested scoring is not a distinct
// implementation in that lane SURFACES the fallback as a named degraded stage,
// using the identical string vocabulary as the Swift port. The genuinely-
// implemented combos (UnionBest+MatrixAware; Hybrid/CorpusOnly+Rrf) record no
// fallback stage. Parity with Swift ScoringFallbackDispositionTests §13.
//
// H-1  LocusOnly + MatrixAware → "locusOnly.matrixAware"
// H-2  CorpusOnly + MatrixAware → "corpusOnly.matrixAware"
// H-3  Hybrid + MatrixAware → "hybrid.matrixAware"
// H-4  UnionBest + Rrf → "unionBest.rrf"
// H-5  SUBTLETY: UnionBest + MatrixAware → NO fallback (real weighted pipeline)
// H-6  SUBTLETY: Hybrid + Rrf → NO fallback (real RRF fusion)
//
// Vector store registered, no corpus (parity with Swift
// CorpusOnlyAllowDegradedVocabularyTests):
// corpus_only_vector_store_only_fail_closed_refuses_corpus_lane
//      CorpusOnly + FailClosed → RecallLaneUnavailable { lane: Corpus }
// corpus_only_vector_store_only_allow_degraded_records_degraded
//      CorpusOnly + AllowDegraded → "corpusOnly.degraded" first, the
//      LocusOnly recall: LocusOnly plan, every final 1.0, no vector column
// hybrid_vector_store_only_returns_locus_only
//      Hybrid → the same hits as with no vector store; no vector column
// ---------------------------------------------------------------------------

#[test]
fn h1_locus_only_matrix_aware_surfaces_fallback() {
    let (coord, h) = open_one();
    coord.capture(&h, cap_frame("sedimentary basin formation", "geology"), NOW).expect("capture");
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::LocusOnly,
        GLKRecallScoring::MatrixAware,
        5,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    );
    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored");
    assert!(
        result.degraded_stages.iter().any(|s| s == "locusOnly.matrixAware"),
        "locusOnly+matrixAware must name the raw fallback; got: {:?}",
        result.degraded_stages
    );
}

#[test]
fn h2_corpus_only_matrix_aware_surfaces_fallback() {
    let (coord, h) = open_wired_estate();
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::CorpusOnly,
        GLKRecallScoring::MatrixAware,
        5,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("metamorphic rock formation");
    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored");
    assert!(
        result.degraded_stages.iter().any(|s| s == "corpusOnly.matrixAware"),
        "corpusOnly+matrixAware must name the rrf fallback; got: {:?}",
        result.degraded_stages
    );
}

#[test]
fn h3_hybrid_matrix_aware_surfaces_fallback() {
    let (coord, h) = open_wired_estate();
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::Hybrid,
        GLKRecallScoring::MatrixAware,
        5,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("metamorphic rock formation");
    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored");
    assert!(
        result.degraded_stages.iter().any(|s| s == "hybrid.matrixAware"),
        "hybrid+matrixAware must name the rrf fallback; got: {:?}",
        result.degraded_stages
    );
}

#[test]
fn h4_union_best_rrf_surfaces_fallback() {
    let (coord, h) = open_wired_estate();
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::Rrf,
        5,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("metamorphic rock formation");
    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored");
    assert!(
        result.degraded_stages.iter().any(|s| s == "unionBest.rrf"),
        "unionBest+rrf must name the raw fallback; got: {:?}",
        result.degraded_stages
    );
}

#[test]
fn h5_union_best_matrix_aware_records_no_fallback() {
    let (coord, h) = open_wired_estate();
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::MatrixAware,
        5,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("metamorphic rock formation");
    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored");
    assert!(
        !result.degraded_stages.iter().any(|s| s == "unionBest.rrf"
            || s == "unionBest.matrixAware"),
        "unionBest+matrixAware is the real weighted pipeline, not a fallback; got: {:?}",
        result.degraded_stages
    );
}

#[test]
fn h6_hybrid_rrf_records_no_fallback() {
    let (coord, h) = open_wired_estate();
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::Hybrid,
        GLKRecallScoring::Rrf,
        5,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("metamorphic rock formation");
    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored");
    assert!(
        !result.degraded_stages.iter().any(|s| s == "hybrid.matrixAware"),
        "hybrid+rrf is real RRF fusion, not a fallback; got: {:?}",
        result.degraded_stages
    );
}

#[test]
fn corpus_only_vector_store_only_fail_closed_refuses_corpus_lane() {
    let (mut coord, h, store) = vector_store_estate();
    coord.register_vector_store(&h, store);
    let result = coord.recall_scored(
        &h, entity_request(GLKRecallMode::CorpusOnly, RecallFallbackPolicy::FailClosed), NOW + 2);
    assert!(
        matches!(result, Err(VerbDispatchError::RecallLaneUnavailable { lane: RecallLane::Corpus })),
        "a missing corpus refuses CorpusOnly under FailClosed whatever vector store is registered"
    );
}

#[test]
fn corpus_only_vector_store_only_allow_degraded_records_degraded() {
    let (mut coord, h, store) = vector_store_estate();
    coord.register_vector_store(&h, store);
    let result = coord
        .recall_scored(&h, entity_request(GLKRecallMode::CorpusOnly, RecallFallbackPolicy::AllowDegraded), NOW + 2)
        .expect("recall_scored");
    assert_eq!(
        result.degraded_stages.first().map(String::as_str),
        Some("corpusOnly.degraded"),
        "got: {:?}",
        result.degraded_stages
    );
    assert_eq!(result.hits.len(), 2, "the locus fallback returns both captured drawers");
    assert_eq!(result.plan.effective_mode, GLKRecallMode::LocusOnly);
    assert!(
        result.hits.iter().all(|hit| hit.score.final_score == 1.0 && hit.score.vector == 0.0),
        "every LocusOnly final is 1.0 and no hit has a vector column: {:?}",
        result.hits.iter().map(|hit| (hit.score.final_score, hit.score.vector)).collect::<Vec<_>>()
    );
}

#[test]
fn hybrid_vector_store_only_returns_locus_only() {
    let (mut coord, h, store) = vector_store_estate();
    let request = || entity_request(GLKRecallMode::Hybrid, RecallFallbackPolicy::FailClosed);
    let ids = |r: &genius_locus_kit::recall::GLKRecallResult| r.hits.iter().map(|hit| hit.id.clone()).collect::<Vec<_>>();
    let without_store = coord.recall_scored(&h, request(), NOW + 2).expect("recall without a vector store");
    coord.register_vector_store(&h, store);
    let with_store = coord.recall_scored(&h, request(), NOW + 2).expect("recall with a vector store");
    assert_eq!(ids(&with_store), ids(&without_store));
    assert!(
        with_store.hits.iter().all(|hit| hit.score.vector == 0.0),
        "no hit comes from a vector lane: {:?}",
        with_store.hits.iter().map(|hit| hit.score.vector).collect::<Vec<_>>()
    );
}
