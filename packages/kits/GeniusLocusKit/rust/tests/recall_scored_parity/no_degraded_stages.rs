// codechi:test rit
// GROUP E (E-3 to E-4): degraded_stages stays empty when the lanes succeed
// and when the mode never attempts them.

use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin,
};
use locus_kit::filter::{Filter, RecallFrame};

use crate::attached_corpus::register_attached;

use super::support::{cap_frame, make_corpus_for_test, make_vector_store_for_test, open_one, NOW};

/// E-3: Happy path — no seam injected, corpus+vector registered.
///
/// degraded_stages must be empty when both lanes complete without error.
/// Mirrors Swift DegradedStagesHappyPathTests (§10).
#[test]
fn e3_happy_path_no_degraded_stages_when_lanes_succeed() {
    let (mut coord, h) = open_one();

    let drawer = coord
        .capture(&h, cap_frame("metamorphic rock formation pressure temperature", "geology"), NOW)
        .expect("capture");

    let corpus = make_corpus_for_test(&coord, &h);
    assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");

    let vector_store = make_vector_store_for_test();
    let engram = corpus.embed(&drawer.content).expect("embed for index");
    vector_store
        .add_vector(&drawer.id, &engram, &corpus.model_id(), "1", NOW)
        .expect("add_vector");

    register_attached(&mut coord, &h, corpus);
    coord.register_vector_store(&h, vector_store);

    // No seam injection — happy path.
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::Hybrid,
        GLKRecallScoring::Rrf,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("metamorphic rock formation");

    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored");

    assert!(
        result.degraded_stages.is_empty(),
        "happy path must produce empty degraded_stages; got: {:?}",
        result.degraded_stages
    );
}

/// E-4: locusOnly mode with seam not applicable — degraded_stages is empty.
///
/// locusOnly never attempts the corpus/vector stages. Injecting the vector
/// seam has no effect on a locusOnly request. degraded_stages must be empty.
/// Confirms gates (3) and (5): locusOnly "absent evidence" is NOT a stage failure.
#[test]
fn e4_locus_only_mode_never_has_degraded_stages() {
    let (mut coord, h) = open_one();

    coord
        .capture(&h, cap_frame("sedimentary basin oil reservoir formation", "geology"), NOW)
        .expect("capture");

    // Wire corpus and vector, inject seam — locusOnly must ignore both.
    let corpus = make_corpus_for_test(&coord, &h);
    register_attached(&mut coord, &h, corpus);
    coord.register_vector_store(&h, make_vector_store_for_test());
    coord.inject_vector_hamming_error("seam that should never fire for locusOnly");
    coord.inject_embed_error("embed seam that should never fire for locusOnly");

    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::LocusOnly,
        GLKRecallScoring::Rrf,
        5,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    );

    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored");

    assert!(
        result.degraded_stages.is_empty(),
        "locusOnly must always produce empty degraded_stages; got: {:?}",
        result.degraded_stages
    );
}
