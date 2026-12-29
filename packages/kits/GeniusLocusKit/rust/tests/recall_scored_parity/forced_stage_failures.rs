// codechi:test rit
// GROUP E (E-1 to E-2): a forced vector-lane stage failure is recorded in
// degraded_stages and the query survives.
// Past 150 lines: GROUP E's two tests (59 and 58 lines), moved whole.

use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallEvidencePath, RecallFallbackPolicy,
    RecallOrigin,
};
use locus_kit::filter::{Filter, RecallFrame};

use crate::attached_corpus::register_attached;

use super::support::{cap_frame, make_corpus_for_test, make_vector_store_for_test, open_one, NOW};

// ---------------------------------------------------------------------------
// GROUP E — P1 fail-loud degradation contract (force-injection tests)
//
// Mirrors the Swift RecallDirectorDegradation suite (13 tests across RecallDirectorDegradationTests and its split-out siblings) for the 2
// stages that exist in the Rust recall path. Stage IDs match the Swift
// canonical vocabulary exactly:
//   "vectorHamming.findNearest"  — VectorStore::find_nearest threw
//   "corpus.embed"               — Corpus::embed threw
//
// Gate criteria (P1, six-point gate):
//   (1) Silent collapse → explicit status + telemetry
//   (3) "Absent evidence" and "stage failed" are DISTINGUISHABLE:
//       stage failed  → degraded_stages contains the stage ID
//       absent evidence → degraded_stages empty (no docs matched the query)
//   (5) Force-tests inject failures at the named stages
// ---------------------------------------------------------------------------

/// E-1: Forced vectorHamming.findNearest failure.
///
/// Injecting the seam causes find_nearest to return an error for the next
/// recall_scored call. Gate checks: query survives (Ok), degraded_stages
/// contains the stage ID, and no VectorHamming evidence appears on any hit
/// (vector lane is dark — scores absent, not zero-faked from a non-existent hit).
#[test]
fn e1_forced_vector_hamming_failure_degrades_stage_and_query_survives() {
    let (mut coord, h) = open_one();

    // Capture a drawer and wire corpus + vector so the multi-lane path fires.
    let drawer = coord
        .capture(&h, cap_frame("stellar nucleosynthesis hydrogen helium fusion", "astrophysics"), NOW)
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

    // Inject the seam: next recall_scored call will see a find_nearest failure.
    coord.inject_vector_hamming_error("test: simulated find_nearest failure");

    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::Hybrid,
        GLKRecallScoring::Rrf,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("stellar nucleosynthesis");

    // Gate (1): query MUST survive — Ok not Err.
    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored must survive stage failure");

    // Gate (3): stage failure is DISTINGUISHABLE from absent evidence.
    assert!(
        result.degraded_stages.contains(&"vectorHamming.findNearest".to_string()),
        "degraded_stages must contain 'vectorHamming.findNearest' after forced failure; \
         got: {:?}",
        result.degraded_stages
    );

    // Vector evidence must be absent — score.vector == 0.0 and no VectorHamming source.
    for hit in &result.hits {
        assert_eq!(
            hit.score.vector, 0.0,
            "hit {} must carry vector score 0.0 when vector lane is degraded; got {}",
            hit.id, hit.score.vector
        );
        assert!(
            !hit.sources.contains(&RecallEvidencePath::VectorHamming),
            "hit {} must NOT carry VectorHamming source when vector lane is degraded; \
             sources: {:?}",
            hit.id, hit.sources
        );
    }
}

/// E-2: Forced corpus.embed failure.
///
/// Injecting the embed seam prevents the embedding from being computed, which
/// makes the entire vector lane dark (embed is the prerequisite for find_nearest).
/// Gate checks: query survives, degraded_stages contains "corpus.embed",
/// no VectorHamming evidence on any hit.
#[test]
fn e2_forced_embed_failure_degrades_stage_and_query_survives() {
    let (mut coord, h) = open_one();

    let drawer = coord
        .capture(&h, cap_frame("quantum chromodynamics quark gluon plasma", "physics"), NOW)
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

    // Inject the embed seam: next recall_scored call will see an embed failure.
    coord.inject_embed_error("test: simulated embed failure");

    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::Hybrid,
        GLKRecallScoring::Rrf,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("quantum chromodynamics");

    // Gate (1): query MUST survive.
    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall_scored must survive embed failure");

    // Gate (3): stage failure distinguishable from absent evidence.
    assert!(
        result.degraded_stages.contains(&"corpus.embed".to_string()),
        "degraded_stages must contain 'corpus.embed' after forced embed failure; \
         got: {:?}",
        result.degraded_stages
    );

    // No VectorHamming evidence — embed failed so find_nearest was never called.
    for hit in &result.hits {
        assert_eq!(
            hit.score.vector, 0.0,
            "hit {} must carry vector score 0.0 when embed is degraded; got {}",
            hit.id, hit.score.vector
        );
        assert!(
            !hit.sources.contains(&RecallEvidencePath::VectorHamming),
            "hit {} must NOT carry VectorHamming source when embed is degraded; \
             sources: {:?}",
            hit.id, hit.sources
        );
    }
}
