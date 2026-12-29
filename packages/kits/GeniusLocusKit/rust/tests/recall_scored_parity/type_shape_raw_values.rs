// codechi:test zit
// GROUP A (A-1 to A-6): raw values, discriminants and constants of the scored
// recall types match Swift.

use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallScoring, RecallEvidencePath, RecallFallbackPolicy, RecallScoreVector,
    RecallWeights,
};

// ---------------------------------------------------------------------------
// GROUP A — type-shape parity
// ---------------------------------------------------------------------------

// A-1: GLKRecallMode raw values match Swift enum rawValues (all 5 cases).
#[test]
fn a1_glk_recall_mode_raw_values_match_swift() {
    assert_eq!(GLKRecallMode::LocusOnly.raw_value(),       "locusOnly");
    assert_eq!(GLKRecallMode::CorpusOnly.raw_value(),      "corpusOnly");
    assert_eq!(GLKRecallMode::Hybrid.raw_value(),          "hybrid");
    assert_eq!(GLKRecallMode::UnionBest.raw_value(),       "unionBest");
    assert_eq!(GLKRecallMode::NodeTreeNative.raw_value(),  "nodeTreeNative");
}

// A-2: GLKRecallScoring raw values match Swift enum rawValues.
#[test]
fn a2_glk_recall_scoring_raw_values_match_swift() {
    assert_eq!(GLKRecallScoring::Raw.raw_value(),         "raw");
    assert_eq!(GLKRecallScoring::Rrf.raw_value(),         "rrf");
    assert_eq!(GLKRecallScoring::MatrixAware.raw_value(), "matrixAware");
}

// A-3: RecallEvidencePath raw values match Swift enum rawValues.
#[test]
fn a3_recall_evidence_path_raw_values_match_swift() {
    assert_eq!(RecallEvidencePath::LocusBitmap.raw_value(),         "locusBitmap");
    assert_eq!(RecallEvidencePath::LocusGraph.raw_value(),          "locusGraph");
    assert_eq!(RecallEvidencePath::CorpusBm25.raw_value(),          "corpusBM25");
    assert_eq!(RecallEvidencePath::VectorHamming.raw_value(),       "vectorHamming");
    assert_eq!(RecallEvidencePath::MatrixFieldPresence.raw_value(), "matrixFieldPresence");
    assert_eq!(RecallEvidencePath::MatrixCorrelation.raw_value(),   "matrixCorrelation");
    assert_eq!(RecallEvidencePath::MatrixCoOccurrence.raw_value(),  "matrixCoOccurrence");
    assert_eq!(RecallEvidencePath::MatrixTemporal.raw_value(),      "matrixTemporal");
    assert_eq!(RecallEvidencePath::GraphCoherence.raw_value(),      "graphCoherence");
    assert_eq!(RecallEvidencePath::LearnedPreference.raw_value(),   "learnedPreference");
}

// A-4: RecallFallbackPolicy discriminants are structurally correct.
#[test]
fn a4_recall_fallback_policy_discriminants() {
    // Both cases must be constructable and distinguishable.
    let fc = RecallFallbackPolicy::FailClosed;
    let ad = RecallFallbackPolicy::AllowDegraded;
    assert_ne!(fc, ad);
    assert_eq!(fc, RecallFallbackPolicy::FailClosed);
    assert_eq!(ad, RecallFallbackPolicy::AllowDegraded);
}

// A-5: RecallScoreVector::locus(v) sets locus=v, all others 0.0, final=v.
// Mirrors Swift RecallScoreVector.locus(_:) factory.
#[test]
fn a5_recall_score_vector_locus_factory() {
    let sv = RecallScoreVector::locus(0.75);
    assert!((sv.locus   - 0.75).abs() < 1e-6, "locus should be 0.75");
    assert!((sv.bm25           ).abs() < 1e-6, "bm25 should be 0.0");
    assert!((sv.vector         ).abs() < 1e-6, "vector should be 0.0");
    assert!((sv.field_fit      ).abs() < 1e-6, "field_fit should be 0.0");
    assert!((sv.co_occurrence  ).abs() < 1e-6, "co_occurrence should be 0.0");
    assert!((sv.temporal       ).abs() < 1e-6, "temporal should be 0.0");
    assert!((sv.graph          ).abs() < 1e-6, "graph should be 0.0");
    assert!((sv.preference     ).abs() < 1e-6, "preference should be 0.0");
    assert!((sv.redundancy_penalty).abs() < 1e-6, "redundancy_penalty should be 0.0");
    assert!((sv.final_score - 0.75).abs() < 1e-6, "final_score should be 0.75");
}

// A-5b: RecallScoreVector::ZERO has all fields at 0.0.
#[test]
fn a5b_recall_score_vector_zero_constant() {
    let z = RecallScoreVector::ZERO;
    assert_eq!(z.locus, 0.0);
    assert_eq!(z.bm25, 0.0);
    assert_eq!(z.vector, 0.0);
    assert_eq!(z.field_fit, 0.0);
    assert_eq!(z.co_occurrence, 0.0);
    assert_eq!(z.temporal, 0.0);
    assert_eq!(z.graph, 0.0);
    assert_eq!(z.preference, 0.0);
    assert_eq!(z.redundancy_penalty, 0.0);
    assert_eq!(z.final_score, 0.0);
}

// A-6: RecallWeights::UNIFORM — four primary lanes at 0.25, three at 0.0.
// Mirrors Swift RecallWeights.uniform static.
#[test]
fn a6_recall_weights_uniform() {
    let w = RecallWeights::UNIFORM;
    assert!((w.locus   - 0.25).abs() < 1e-6, "locus weight should be 0.25");
    assert!((w.bm25    - 0.25).abs() < 1e-6, "bm25 weight should be 0.25");
    assert!((w.vector  - 0.25).abs() < 1e-6, "vector weight should be 0.25");
    assert!((w.matrix  - 0.25).abs() < 1e-6, "matrix weight should be 0.25");
    assert!((w.field_fit      ).abs() < 1e-6, "field_fit weight should be 0.0");
    assert!((w.diversity      ).abs() < 1e-6, "diversity weight should be 0.0");
    assert!((w.graph          ).abs() < 1e-6, "graph weight should be 0.0");
}
