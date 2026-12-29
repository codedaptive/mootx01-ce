// codechi:test zit
// The anti-redundant presets: the dark-FDC form and the per-signal
// anti-similarity forms.

use genius_locus_kit::recall::RecallShape;

#[test]
fn anti_redundant_inverts_fdc_and_suppresses_bm25_hamming() {
    let s = RecallShape::preset("anti_redundant").unwrap();
    // FDC is dark: nothing is inverted, the suppression and narrow frontier remain.
    assert!(s.anti_similar_lanes.is_empty());
    // BM25 and Hamming are suppressed so lexical near-duplicates cannot dominate.
    assert!(s.weight("bm25") < 0.0);
    assert!(s.weight("hamming") < 0.0);
    // Frontier narrowed to the floor so the engine does not haul a wide pool of duplicates.
    assert_eq!(
        s.effective_frontier_k(200),
        RecallShape::FRONTIER_K_FLOOR
    );
}

// --- Per-signal anti-similarity presets ---

#[test]
fn anti_redundant_ri_inverts_ri_and_suppresses_bm25_hamming() {
    let s = RecallShape::preset("anti_redundant_ri").unwrap();
    // RI lane is anti-similar (farthest-neighbour direction).
    assert!(s.is_anti_similar(RecallShape::DENSE_RANDOM_INDEXING));
    // Only RI is anti-similar.
    assert_eq!(s.anti_similar_lanes.len(), 1);
    // Anti-similar flag flips direction, not magnitude — RI weight stays at 1.0.
    assert_eq!(s.weight(RecallShape::DENSE_RANDOM_INDEXING), 1.0);
    // BM25 and Hamming suppressed.
    assert!(s.weight("bm25") < 0.0);
    assert!(s.weight("hamming") < 0.0);
    // Frontier narrowed to the floor.
    assert_eq!(s.effective_frontier_k(200), RecallShape::FRONTIER_K_FLOOR);
    // Catalog description is non-empty.
    assert!(!RecallShape::preset_description("anti_redundant_ri").is_empty());
}

#[test]
fn anti_redundant_lsa_inverts_lsa_and_suppresses_bm25_hamming() {
    let s = RecallShape::preset("anti_redundant_lsa").unwrap();
    // Only LSA is anti-similar; its RI sibling keeps the nearest direction.
    assert!(s.is_anti_similar(RecallShape::DENSE_LSA));
    assert!(!s.is_anti_similar(RecallShape::DENSE_RANDOM_INDEXING));
    assert_eq!(s.anti_similar_lanes.len(), 1);
    assert_eq!(s.weight(RecallShape::DENSE_LSA), 1.0);
    assert!(s.weight("bm25") < 0.0);
    assert!(s.weight("hamming") < 0.0);
    assert_eq!(s.effective_frontier_k(200), RecallShape::FRONTIER_K_FLOOR);
    assert!(!RecallShape::preset_description("anti_redundant_lsa").is_empty());
}
