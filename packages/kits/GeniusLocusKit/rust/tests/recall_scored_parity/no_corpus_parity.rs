// codechi:test rit
// No corpus and no vector store (parity with the Swift twins of the same
// names in camelCase, CorpusOnlyNoCorpusParityTests):
// corpus_only_allow_degraded_discriminative_records_corpus_stage
//      CorpusOnly + Discriminative + AllowDegraded → the LocusOnly stage
//      renamed: ["corpusOnly.degraded", "corpusOnly.discriminative"]
// corpus_only_allow_degraded_matches_locus_only
//      CorpusOnly + AllowDegraded → the LocusOnly recall: LocusOnly plan,
//      frame order, every final 1.0, no anchor
// hybrid_no_corpus_applies_locus_weight
//      Hybrid → the locus lane alone, fused under its Shape weight; no anchor

use std::collections::HashMap;

use genius_locus_kit::recall::{GLKRecallMode, GLKRecallScoring, RecallFallbackPolicy, RecallShape};
use locus_kit::filter::Ordering;

use super::support::{no_corpus_request, three_drawer_estate, NOW};

#[test]
fn corpus_only_allow_degraded_discriminative_records_corpus_stage() {
    let (coord, h, _) = three_drawer_estate();
    let request = no_corpus_request(
        GLKRecallMode::CorpusOnly, GLKRecallScoring::Discriminative, RecallFallbackPolicy::AllowDegraded);
    let result = coord.recall_scored(&h, request, NOW + 3).expect("recall_scored");
    // Swift recallCorpusOnly.swift:49-64: the LocusOnly stages are renamed to
    // the corpusOnly vocabulary (SPEC lists corpusOnly.discriminative) behind
    // "corpusOnly.degraded".
    assert_eq!(result.degraded_stages, vec!["corpusOnly.degraded", "corpusOnly.discriminative"]);
}

#[test]
fn corpus_only_allow_degraded_matches_locus_only() {
    let (coord, h, oldest_first) = three_drawer_estate();
    let mut request = no_corpus_request(
        GLKRecallMode::CorpusOnly, GLKRecallScoring::Rrf, RecallFallbackPolicy::AllowDegraded);
    // Oldest first: the LocusOnly recall keeps the frame's order, where a
    // rank-ramp over event time would put the newest first.
    request.frame.ordering = Ordering::ByEventTimeAsc;
    let result = coord.recall_scored(&h, request, NOW + 3).expect("recall_scored");
    // Swift recallCorpusOnly.swift:34-48: a LocusOnly plan and the LocusOnly
    // recall; the caller's CorpusOnly request stays on the result.
    assert_eq!(result.plan.effective_mode, GLKRecallMode::LocusOnly);
    assert_eq!(result.request.mode, GLKRecallMode::CorpusOnly);
    assert_eq!(result.query_lattice_anchor, None, "LocusOnly compiles no sketch");
    assert_eq!(result.hits.iter().map(|hit| hit.id.clone()).collect::<Vec<_>>(), oldest_first);
    assert!(
        result.hits.iter().all(|hit| hit.score.final_score == 1.0),
        "every LocusOnly final is 1.0: {:?}",
        result.hits.iter().map(|hit| hit.score.final_score).collect::<Vec<_>>()
    );
    assert_eq!(result.degraded_stages, vec!["corpusOnly.degraded"]);
}

#[test]
fn hybrid_no_corpus_applies_locus_weight() {
    let (coord, h, oldest_first) = three_drawer_estate();
    let weighted = |locus: f32| {
        no_corpus_request(GLKRecallMode::Hybrid, GLKRecallScoring::Rrf, RecallFallbackPolicy::FailClosed)
            .with_recall_shape(RecallShape::new(HashMap::from([("locus".to_string(), locus)]), None))
    };
    // Swift fuseLaneLists.swift:57 and :103-105: a row listed only by lanes at
    // weight 0 is not returned.
    let excluded = coord.recall_scored(&h, weighted(0.0), NOW + 3).expect("recall_scored, weight 0");
    assert!(excluded.hits.is_empty(), "locus weight 0 returns nothing: {:?}", excluded.hits);

    // rrf: w / (k + rank), k = 60, rank 1-based, the locus list newest first;
    // no corpus judges the query, so the locus list stands (recallHybrid.swift:73).
    let result = coord.recall_scored(&h, weighted(2.0), NOW + 3).expect("recall_scored, weight 2");
    let newest_first: Vec<String> = oldest_first.into_iter().rev().collect();
    assert_eq!(result.hits.iter().map(|hit| hit.id.clone()).collect::<Vec<_>>(), newest_first);
    let want = [2.0_f64 / 61.0, 2.0 / 62.0, 2.0 / 63.0];
    for (hit, want) in result.hits.iter().zip(want) {
        assert!((hit.score.final_score - want as f32).abs() < 1e-7, "final {} want {want}", hit.score.final_score);
    }
    // recallHybrid.swift:415: the anchor is the sketch's, and no sketch is
    // compiled without a corpus.
    assert_eq!(result.query_lattice_anchor, None);
}
