// codechi:test rit
// GROUP C (C-1 to C-5): the BM25 lane's contribution to real hybrid and
// corpusOnly recall.
// Past 150 lines: GROUP C's five tests are one lettered group, kept in one file.

use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallEvidencePath, RecallFallbackPolicy,
    RecallOrigin,
};
use locus_kit::filter::{Filter, RecallFrame};

use crate::attached_corpus::register_attached;

use super::support::{cap_frame, make_corpus_for_test, open_one, NOW};

// ---------------------------------------------------------------------------
// GROUP C — BM25 and vector lane contributions (real hybrid recall)
// ---------------------------------------------------------------------------

// C-1: BM25 lane contributes — after the attached corpus indexes the drawer
// under its own ID and is registered, a hybrid recall with a matching query produces hits where
// score.bm25 > 0 for the matching drawer.
#[test]
fn c1_bm25_lane_contributes_with_registered_corpus() {
    let (mut coord, h) = open_one();

    // Capture a drawer in the estate.
    let drawer = coord
        .capture(&h, cap_frame("photosynthesis converts sunlight into glucose", "biology"), NOW)
        .expect("capture");

    // Wire the corpus; it indexes the drawer under the drawer's own ID, so the
    // BM25 hit maps back to the same drawer ID as the locus lane.
    let corpus = make_corpus_for_test(&coord, &h);
    assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
    register_attached(&mut coord, &h, corpus);

    // Hybrid recall with a query matching the indexed content.
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::Hybrid,
        GLKRecallScoring::Rrf,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("sunlight glucose");

    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored");
    assert!(!result.hits.is_empty(), "hybrid recall must return at least one hit");

    // The hit for the captured drawer must carry a non-zero BM25 score.
    let hit = result.hits.iter().find(|h_| h_.id == drawer.id)
        .expect("captured drawer must appear in hybrid recall");
    assert!(
        hit.score.bm25 > 0.0,
        "BM25 lane must contribute a positive score for a matching document; \
         got bm25={}", hit.score.bm25
    );
}

// C-2: BM25 lane source evidence — hits that came from the BM25 lane must
// include `RecallEvidencePath::CorpusBm25` in their `sources` vec.
#[test]
fn c2_bm25_lane_hits_carry_corpus_bm25_source() {
    let (mut coord, h) = open_one();

    let drawer = coord
        .capture(&h, cap_frame("neural network gradient descent backpropagation", "ml"), NOW)
        .expect("capture");

    let corpus = make_corpus_for_test(&coord, &h);
    assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
    register_attached(&mut coord, &h, corpus);

    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::Hybrid,
        GLKRecallScoring::Rrf,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("gradient descent");

    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored");
    let hit = result.hits.iter().find(|h_| h_.id == drawer.id)
        .expect("drawer must appear in result");

    assert!(
        hit.sources.contains(&RecallEvidencePath::CorpusBm25),
        "hit from BM25 lane must include CorpusBm25 source; \
         sources: {:?}", hit.sources
    );
}

// C-3: CorpusOnly mode — locus lane is excluded; CorpusBm25 is the primary source.
// The hit should NOT carry LocusBitmap as its only source when BM25 fires.
#[test]
fn c3_corpus_only_mode_uses_bm25_not_locus() {
    let (mut coord, h) = open_one();

    let drawer = coord
        .capture(&h, cap_frame("quantum entanglement superposition measurement", "physics"), NOW)
        .expect("capture");

    let corpus = make_corpus_for_test(&coord, &h);
    assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
    register_attached(&mut coord, &h, corpus);

    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::CorpusOnly,
        GLKRecallScoring::Rrf,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("quantum entanglement");

    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored");
    assert!(!result.hits.is_empty(), "corpusOnly must return hits for matching content");

    // CorpusOnly mode excludes the locus lane: no hit should carry LocusBitmap
    // as its sole source when BM25 fired. The primary source must be CorpusBm25.
    let hit = result.hits.iter().find(|h_| h_.id == drawer.id)
        .expect("drawer must appear in corpusOnly result");
    assert!(
        hit.sources.contains(&RecallEvidencePath::CorpusBm25),
        "corpusOnly hit must carry CorpusBm25 source; sources: {:?}", hit.sources
    );
    assert!(
        !hit.sources.contains(&RecallEvidencePath::LocusBitmap),
        "corpusOnly hit must NOT carry LocusBitmap source; sources: {:?}", hit.sources
    );
}

// C-4: Without registration, hybrid fuses its locus lane alone —
// all hit scores must have bm25=0 and vector=0.
#[test]
fn c4_hybrid_without_registration_runs_the_locus_lane_alone() {
    let (coord, h) = open_one();
    coord.capture(&h, cap_frame("cryptography hash function blockchain", "security"), NOW).expect("capture");

    // No register_corpus, no register_vector_store: the locus lane alone.
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::Hybrid,
        GLKRecallScoring::Rrf,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("cryptography");

    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored");
    assert!(!result.hits.is_empty(), "the locus lane must still return hits");

    for hit in &result.hits {
        assert_eq!(hit.score.bm25, 0.0, "bm25 must be 0 without corpus registration");
        assert_eq!(hit.score.vector, 0.0, "vector must be 0 without vector registration");
    }
}

// C-5: BM25 lane with empty query_text produces no BM25 contribution.
// With a registered corpus but no query, the BM25 lane is skipped.
#[test]
fn c5_bm25_lane_skipped_when_query_text_absent() {
    let (mut coord, h) = open_one();

    let drawer = coord
        .capture(&h, cap_frame("distributed systems consensus Raft Paxos", "engineering"), NOW)
        .expect("capture");

    let corpus = make_corpus_for_test(&coord, &h);
    assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
    register_attached(&mut coord, &h, corpus);

    // Hybrid request WITHOUT query_text — BM25 lane must be skipped.
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::Hybrid,
        GLKRecallScoring::Rrf,
        12,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        // no .with_query_text(...)
        ;
    let mut req = req;
    req.limit = 10;

    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored");
    // With no query the locus lane alone supplies hits (BM25 and vector return empty).
    for hit in &result.hits {
        assert_eq!(hit.score.bm25, 0.0, "bm25 must be 0 without query_text");
    }
}
