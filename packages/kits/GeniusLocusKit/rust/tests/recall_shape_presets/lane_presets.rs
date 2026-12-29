// codechi:test zit
// The lane-steering presets: each forwards, excludes or damps its documented
// lanes and sets its documented frontier, and leave-one-out is reachable by
// zeroing one dense lane.

use genius_locus_kit::recall::RecallShape;
use std::collections::HashMap;

#[test]
fn no_encoder_skips_the_stage_through_signal_encoder_only() {
    let s = RecallShape::preset("no_encoder").unwrap();
    assert_eq!(s.lane_weights.len(), 1);
    assert_eq!(s.weight(RecallShape::SIGNAL_ENCODER), 0.0);
    // The vector column stays at its default.
    assert_eq!(s.weight(RecallShape::SIGNAL_VECTOR), 0.0);
    assert!(!RecallShape::preset_description("no_encoder").is_empty());
}

#[test]
fn precise_amplifies_lexical_and_field_and_narrows_frontier() {
    let s = RecallShape::preset("precise").unwrap();
    assert!(s.weight("bm25") > 1.0);
    assert!(s.weight("dense") > 1.0);
    // Narrow frontier = floor.
    assert_eq!(s.effective_frontier_k(200), RecallShape::FRONTIER_K_FLOOR);
}

#[test]
fn conceptual_amplifies_distributional_and_damps_keyword() {
    let s = RecallShape::preset("conceptual").unwrap();
    assert!(s.weight(RecallShape::DENSE_RANDOM_INDEXING) > 1.0);
    // bm25 damped below neutral but not excluded.
    assert!(s.weight("bm25") < 1.0 && s.weight("bm25") > 0.0);
}

#[test]
fn broad_forwards_all_lanes_and_widens_frontier() {
    let s = RecallShape::preset("broad").unwrap();
    assert!(s.weight("locus") > 1.0);
    assert!(s.weight("bm25") > 1.0);
    assert!(s.weight("hamming") > 1.0);
    assert!(s.weight("dense") > 1.0);
    assert_eq!(s.effective_frontier_k(64), RecallShape::FRONTIER_K_CEILING);
}

#[test]
fn lexical_zeroes_the_vector_lanes() {
    let s = RecallShape::preset("lexical").unwrap();
    assert!(s.weight("bm25") > 1.0);
    // The vector lanes are EXCLUDED (==0), not merely absent.
    assert_eq!(s.weight("dense"), 0.0);
    assert_eq!(s.weight("hamming"), 0.0);
}

#[test]
fn not_lexical_zeroes_keyword_and_field() {
    let s = RecallShape::preset("not_lexical").unwrap();
    assert_eq!(s.weight("bm25"), 0.0);
    // A lane it does not name stays neutral.
    assert_eq!(s.weight("locus"), 1.0);
}

#[test]
fn associative_amplifies_ri_and_nmf_and_widens() {
    let s = RecallShape::preset("associative").unwrap();
    assert!(s.weight(RecallShape::DENSE_RANDOM_INDEXING) > 1.0);
    assert_eq!(s.effective_frontier_k(64), RecallShape::FRONTIER_K_CEILING);
}

#[test]
fn consensus_forwards_every_dense_signal_and_narrows() {
    let s = RecallShape::preset("consensus").unwrap();
    for key in RecallShape::DENSE_SIGNALS {
        assert!(s.weight(key) > 0.0, "{key} should be forwarded, not excluded");
    }
    assert_eq!(s.effective_frontier_k(200), RecallShape::FRONTIER_K_FLOOR);
}

#[test]
fn forward_presets_isolate_one_dense_signal() {
    // ri_forward amplifies RI and EXCLUDES the other distributional siblings.
    let s = RecallShape::preset("ri_forward").unwrap();
    assert!(s.weight(RecallShape::DENSE_RANDOM_INDEXING) > 1.0);
    // The shipped dense roster is RI + LSA: the LSA sibling is present at zero
    // weight so only RI's geometry votes. Mirrors the Swift `forwardPresets` pin.
    let expected: HashMap<String, f32> = HashMap::from([
        (RecallShape::DENSE_RANDOM_INDEXING.to_string(), 1.5),
        (RecallShape::DENSE_LSA.to_string(), 0.0),
    ]);
    assert_eq!(s.lane_weights, expected);
}

#[test]
fn fast_keeps_hamming_only() {
    let s = RecallShape::preset("fast").unwrap();
    assert!(s.weight("hamming") > 1.0);
    assert_eq!(s.weight("dense"), 0.0);
}

#[test]
fn session_hybrid_amplifies_bm25_dense_temporal() {
    // session_hybrid is the session-granularity preset: bm25 (keyword match
    // for conversation fragments), dense (semantic similarity), temporal
    // (recency within the session window) all amplified above neutral.
    // No lanes excluded — session_hybrid is additive over balanced.
    let s = RecallShape::preset("session_hybrid").unwrap();
    assert!(s.weight("bm25") > 1.0, "bm25 must be amplified");
    assert!(s.weight("dense") > 1.0, "dense must be amplified");
    assert!(s.weight("temporal") > 1.0, "temporal must be amplified");
    // Lanes not named stay neutral.
    assert_eq!(s.weight("locus"), 1.0, "locus should be neutral");
    assert_eq!(s.weight("hamming"), 1.0, "hamming should be neutral");
    // Description is non-empty.
    assert!(
        !RecallShape::preset_description("session_hybrid").is_empty(),
        "session_hybrid must have a catalog description"
    );
}

#[test]
fn leave_one_out_is_reachable_by_zeroing_a_dense_lane() {
    // The documented leave-one-out pattern: take a forward shape and zero ONE
    // dense lane. consensus + zero LSA ablates exactly LSA; the shipped dense
    // roster is RI + LSA (`DENSE_SIGNALS`), so RI is the sibling that survives.
    let base = RecallShape::preset("consensus").unwrap();
    let mut weights = base.lane_weights.clone();
    {
        weights.insert(RecallShape::DENSE_LSA.to_string(), 0.0);
        // Clone: the second block below reuses `weights` to ablate RI.
        let ablated = RecallShape::new(weights.clone(), base.frontier_k);
        assert_eq!(ablated.weight(RecallShape::DENSE_LSA), 0.0);
        assert!(ablated.weight(RecallShape::DENSE_RANDOM_INDEXING) > 0.0);
    }
    {
        weights.insert(RecallShape::DENSE_RANDOM_INDEXING.to_string(), 0.0);
        let ablated = RecallShape::new(weights, base.frontier_k);
        assert_eq!(ablated.weight(RecallShape::DENSE_RANDOM_INDEXING), 0.0);
        assert_eq!(ablated.weight("dense"), 1.0);
    }
}
