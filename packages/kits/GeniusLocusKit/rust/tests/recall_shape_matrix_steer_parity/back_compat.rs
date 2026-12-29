// codechi:test zit
// (e): nil shape and an all-ones shape are byte-identical.

use std::sync::Arc;

use super::support::{
    matrix_req, seed_matrix_tier, shape, ConstantGraphCache, ConstantPreferenceStore, NOW,
};
use super::two_drawer_estate;

// MARK: - (e) nil shape == all-ones shape, byte-identical (back-compat)

/// nil shape and an explicit all-ones shape over EVERY steerable key (retrieval +
/// matrix/graph/preference) must produce BYTE-IDENTICAL unionBest output — ids,
/// order, and fused finals — with the matrix tier registered (the live columns
/// non-zero). The production back-compat contract for 6b-modifiers-matrix-steer.
#[test]
fn nil_shape_equals_all_ones_across_all_columns() {
    let (mut coord, h, d1, d2) = two_drawer_estate();
    seed_matrix_tier(&mut coord, &h, &d1, &d2);
    // Register the graph / preference caches too so EVERY steerable column is live,
    // mirroring Swift RecallShapeMatrixSteerTests.nilShapeEqualsAllOnesAcrossAllColumns.
    coord.register_graph_cache(&h, Arc::new(ConstantGraphCache { score: 0.8 }));
    coord.register_preference_store(&h, Arc::new(ConstantPreferenceStore { score: 0.9 }));

    let ones = shape(&[
        ("locus", 1.0), ("bm25", 1.0), ("hamming", 1.0), ("dense", 1.0),
        ("fieldFit", 1.0), ("coOccurrence", 1.0), ("temporal", 1.0),
        ("graph", 1.0), ("preference", 1.0),
    ]);

    let nil_result = coord.recall_scored(&h, matrix_req(None), NOW + 10).expect("nil");
    let ones_result = coord.recall_scored(&h, matrix_req(Some(ones)), NOW + 11).expect("ones");

    assert_eq!(
        nil_result.hits.iter().map(|hit| hit.id.clone()).collect::<Vec<_>>(),
        ones_result.hits.iter().map(|hit| hit.id.clone()).collect::<Vec<_>>(),
        "all-ones shape must produce the same unionBest id order as nil shape"
    );
    for (a, b) in nil_result.hits.iter().zip(ones_result.hits.iter()) {
        assert_eq!(a.id, b.id);
        assert_eq!(
            a.score.final_score, b.score.final_score,
            "fused final must be byte-identical at all-ones; {}: nil={} ones={}",
            a.id, a.score.final_score, b.score.final_score
        );
        assert_eq!(a.score.temporal, b.score.temporal, "temporal byte-identical; {}", a.id);
        assert_eq!(a.score.co_occurrence, b.score.co_occurrence, "coOccurrence byte-identical; {}", a.id);
        assert_eq!(a.score.field_fit, b.score.field_fit, "fieldFit byte-identical; {}", a.id);
        assert_eq!(a.score.graph, b.score.graph, "graph byte-identical; {}", a.id);
        assert_eq!(a.score.preference, b.score.preference, "preference byte-identical; {}", a.id);
        // CROSS-PORT CONFORMANCE (cross-port RecallShape steering): a constant cache (0.8 graph,
        // 0.9 preference) gives every candidate the same column value, so it is
        // measured-uniform and normalizes to exactly 0.5 — the SAME value Swift's
        // RecallShapeMatrixSteerTests produces over the same fixture. Pinning the
        // value here proves the columns are LIVE and agree cross-port, not merely
        // self-consistent within Rust.
        assert_eq!(a.score.graph, 0.5, "graph column must normalize to 0.5 (constant-uniform); {}", a.id);
        assert_eq!(a.score.preference, 0.5, "preference column must normalize to 0.5 (constant-uniform); {}", a.id);
    }
}
