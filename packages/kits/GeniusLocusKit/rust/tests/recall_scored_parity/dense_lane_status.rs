// codechi:test rit
// GROUP D (D-1 to D-4, D-6 empty query): the dense_lane_status a recall
// carries for each reason the dense lane did or did not run.
// Past 150 lines: these five GROUP D status tests are one behaviour, kept in one file.

use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin,
};
use locus_kit::filter::{Filter, RecallFrame};

use crate::attached_corpus::register_attached;

use super::support::{cap_frame, make_corpus_for_test, open_one, NOW};

// ---------------------------------------------------------------------------
// GROUP D — dense_lane_status parity with Swift GLKRecallResult.denseLaneStatus
//
// Verifies the Rust GLKRecallResult.dense_lane_status field mirrors the Swift
// denseLaneStatus field contract (GLKRecallResult.swift):
//   D-1  locusOnly carries None (lane not attempted — mode doesn't use dense lane).
//   D-2  unionBest with no corpus → dark:noCorpus.
//   D-3  unionBest with deterministic corpus + nothing indexed → dark:noFloatRows.
//   D-4  unionBest with an indexed drawer → None (lane ran and produced hits).
//   D-5  unionBest dark path with ThrowingFloatProvider → dark:providerOptOut.
//   D-6  unionBest with corpus + empty query → dark:emptyQuery.
//
// The deterministic Corpus provider (FloatSimHashEmbeddingProvider) supports
// embed_float — it returns a valid probe vector — so an empty corpus produces
// dark:noFloatRows (store has no float rows), NOT dark:providerOptOut.
// ---------------------------------------------------------------------------

/// D-1: locusOnly result carries dense_lane_status = None.
#[test]
fn d1_locus_only_dense_lane_status_is_none() {
    let (coord, h) = open_one();
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::LocusOnly,
        GLKRecallScoring::Rrf,
        5,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    );

    let result = coord.recall_scored(&h, req, NOW).expect("recall_scored");
    assert!(
        result.dense_lane_status.is_none(),
        "locusOnly dense_lane_status must be None; got {:?}", result.dense_lane_status
    );
}

/// D-2: unionBest with no corpus registered → dark:noCorpus. The tag tells callers
/// the lane was not attempted for lack of a corpus, as distinct from a lane that
/// ran and produced hits.
#[test]
fn d2_union_best_no_corpus_dense_lane_status_is_dark_no_corpus() {
    let (coord, h) = open_one();
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::Rrf,
        5,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("dense float lane test");

    let result = coord.recall_scored(&h, req, NOW).expect("recall_scored");
    assert_eq!(
        result.dense_lane_status.as_deref(),
        Some("dark:noCorpus"),
        "unionBest with no corpus must carry dark:noCorpus; got {:?}",
        result.dense_lane_status
    );
}

/// D-6: unionBest with corpus registered but empty query text → dark:emptyQuery.
/// The float index cannot be queried without a query string.
#[test]
fn d6_union_best_corpus_empty_query_dense_lane_status_is_dark_empty_query() {
    let (mut coord, h) = open_one();
    let corpus = make_corpus_for_test(&coord, &h);
    register_attached(&mut coord, &h, corpus);

    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::Rrf,
        12,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        // no query text → empty string after Option::unwrap_or_default
        ;
    let mut req = req;
    req.limit = 5;

    let result = coord.recall_scored(&h, req, NOW).expect("recall_scored");
    assert_eq!(
        result.dense_lane_status.as_deref(),
        Some("dark:emptyQuery"),
        "unionBest with corpus + empty query must carry dark:emptyQuery; got {:?}",
        result.dense_lane_status
    );
}

/// D-3: unionBest with deterministic corpus + nothing indexed → dark:noFloatRows.
/// The deterministic provider supports embed_float (returns 32 floats) so the
/// probe succeeds; the store has no float rows → UnavailableNoFloatRows.
#[test]
fn d3_union_best_corpus_no_ingest_dense_lane_status_dark_no_float_rows() {
    let (mut coord, h) = open_one();

    let corpus = make_corpus_for_test(&coord, &h);
    register_attached(&mut coord, &h, corpus);

    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::Rrf,
        5,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("dense float lane test");

    let result = coord.recall_scored(&h, req, NOW).expect("recall_scored");
    assert_eq!(
        result.dense_lane_status.as_deref(),
        Some("dark:noFloatRows"),
        "deterministic corpus with nothing indexed must produce dark:noFloatRows; got {:?}",
        result.dense_lane_status
    );
}

/// D-4: unionBest with indexed content → dense_lane_status = None
/// (the lane ran and contributed hits — no dark marker).
#[test]
fn d4_union_best_with_ingest_dense_lane_status_is_none_on_hits() {
    let (mut coord, h) = open_one();

    let drawer = coord
        .capture(&h, cap_frame("dense float lane integration test content", "float-test"), NOW)
        .expect("capture");

    let corpus = make_corpus_for_test(&coord, &h);
    assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
    register_attached(&mut coord, &h, corpus);

    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::Rrf,
        5,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("float lane integration test");

    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored");
    // Dense lane ran and produced hits → no dark marker.
    assert!(
        result.dense_lane_status.is_none(),
        "dense lane with hits must carry None dense_lane_status; got {:?}",
        result.dense_lane_status
    );
}
