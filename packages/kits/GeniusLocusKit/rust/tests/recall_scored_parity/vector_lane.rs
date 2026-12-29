// codechi:test rit
// GROUP C (C-6 to C-7): the vector lane's contribution to real hybrid and
// unionBest recall.

use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallEvidencePath, RecallFallbackPolicy,
    RecallOrigin,
};
use locus_kit::filter::{Filter, RecallFrame};

use crate::attached_corpus::register_attached;

use super::support::{cap_frame, make_corpus_for_test, make_vector_store_for_test, open_one, NOW};

// C-6: Vector lane contributes — after the drawer is indexed and the corpus and
// vector store registered, hybrid recall with a matching query produces hits with score.vector > 0.
// The Deterministic embedding provider produces the same engram for the same text,
// so the probe embedding matches the indexed embedding exactly (distance=0,
// score=1.0).
#[test]
fn c6_vector_lane_contributes_with_registered_corpus_and_vector_store() {
    let (mut coord, h) = open_one();

    let drawer = coord
        .capture(&h, cap_frame("abstract algebra group theory ring field", "math"), NOW)
        .expect("capture");

    // Wire corpus (for embed) and vector store (for find_nearest).
    let corpus = make_corpus_for_test(&coord, &h);
    assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");

    // Index the drawer's embedding into the vector store.
    let vector_store = make_vector_store_for_test();
    let engram = corpus.embed(&drawer.content).expect("embed");
    vector_store
        .add_vector(&drawer.id, &engram, &corpus.model_id(), "1", NOW)
        .expect("add_vector");

    register_attached(&mut coord, &h, corpus);
    coord.register_vector_store(&h, vector_store);

    // Hybrid recall with the same text as the indexed document.
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::Hybrid,
        GLKRecallScoring::Rrf,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("abstract algebra group theory");

    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored");
    assert!(!result.hits.is_empty(), "hybrid with vector must return hits");

    let hit = result.hits.iter().find(|h_| h_.id == drawer.id)
        .expect("drawer must appear in hybrid+vector result");

    assert!(
        hit.score.vector > 0.0,
        "vector lane must contribute a positive score for an indexed document; \
         got vector={}", hit.score.vector
    );
    assert!(
        hit.sources.contains(&RecallEvidencePath::VectorHamming),
        "vector lane hit must carry VectorHamming source; sources: {:?}", hit.sources
    );
}

// C-7: UnionBest with registered corpus+vector populates union_profile (non-None).
#[test]
fn c7_union_best_with_corpus_and_vector_populates_union_profile() {
    let (mut coord, h) = open_one();

    let drawer = coord
        .capture(&h, cap_frame("type theory lambda calculus category theory", "cs"), NOW)
        .expect("capture");

    let corpus = make_corpus_for_test(&coord, &h);
    assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");

    let vector_store = make_vector_store_for_test();
    let engram = corpus.embed(&drawer.content).expect("embed");
    vector_store
        .add_vector(&drawer.id, &engram, &corpus.model_id(), "1", NOW)
        .expect("add_vector");

    register_attached(&mut coord, &h, corpus);
    coord.register_vector_store(&h, vector_store);

    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::MatrixAware,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("lambda calculus");

    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored");
    assert!(
        result.union_profile.is_some(),
        "unionBest with registered corpus+vector must populate union_profile"
    );
}
