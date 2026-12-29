// codechi:test zit
// (a)-(c): the anti-similar dense lane and the dropped dissimilar tail.

use super::support::{has_dense_provenance, large_estate, nearest_dropped_drawer, union_best_rrf, MINILM_ID, NOW};

// (a) an anti-similar lane surfaces dissimilar drawers in unionBest.
#[test]
// slow: the dense pool must exceed PINNED_FRONTIER_K (64); the shared 80-row golden input exposes the dropped tail.
fn anti_similar_lane_surfaces_dissimilar() {
    let (coord, h, ids, query) = large_estate();
    let dense_key = format!("dense:{MINILM_ID}");

    let nearest = coord
        .recall_scored(&h, union_best_rrf(&query, &[], &[]), NOW + 1000)
        .expect("recall nearest");
    let dropped = nearest_dropped_drawer(&nearest, &ids)
        .expect("test setup: corpus must exceed frontier_k so a dissimilar tail is dropped");
    assert!(!has_dense_provenance(&nearest, &dropped));

    let anti = coord
        .recall_scored(&h, union_best_rrf(&query, &[], &[&dense_key]), NOW + 1001)
        .expect("recall anti-similar");
    assert!(
        has_dense_provenance(&anti, &dropped),
        "anti-similar dense lane must surface the dissimilar drawer that nearest dropped"
    );
}

// (b) DISTINCTNESS — anti-similar+positive differs from nearest+negative weight.
#[test]
// slow: the dense pool must exceed PINNED_FRONTIER_K (64); the shared 80-row golden input distinguishes retrieval from reweighting.
fn anti_similar_distinct_from_negative_weight() {
    let (coord, h, ids, query) = large_estate();
    let dense_key = format!("dense:{MINILM_ID}");

    let baseline = coord
        .recall_scored(&h, union_best_rrf(&query, &[], &[]), NOW + 1000)
        .expect("recall baseline");
    let dropped = nearest_dropped_drawer(&baseline, &ids)
        .expect("test setup: a dissimilar tail drawer must be dropped");

    // anti-similar + positive (forward the dissimilar).
    let anti = coord
        .recall_scored(
            &h,
            union_best_rrf(&query, &[(&dense_key, 1.0)], &[&dense_key]),
            NOW + 1001,
        )
        .expect("recall anti");
    // nearest + negative (demote the similar) — NOT anti-similar.
    let neg = coord
        .recall_scored(&h, union_best_rrf(&query, &[(&dense_key, -1.0)], &[]), NOW + 1002)
        .expect("recall neg");

    assert!(
        has_dense_provenance(&anti, &dropped),
        "anti-similar path must give the dissimilar drawer dense provenance (forwards the farthest)"
    );
    assert!(
        !has_dense_provenance(&neg, &dropped),
        "negative-weight path must NOT give the dissimilar drawer dense provenance (never retrieved)"
    );
}

// (c) anti-similar composes with a signed weight: same farthest retrieval, w>0
//     and w<0 both target the dissimilar drawer.
#[test]
// slow: the dense pool must exceed PINNED_FRONTIER_K (64); the shared 80-row golden input retains a dropped tail under both signed weights.
fn anti_similar_composes_with_weight() {
    let (coord, h, ids, query) = large_estate();
    let dense_key = format!("dense:{MINILM_ID}");

    let baseline = coord
        .recall_scored(&h, union_best_rrf(&query, &[], &[]), NOW + 1000)
        .expect("recall baseline");
    let dropped = nearest_dropped_drawer(&baseline, &ids)
        .expect("test setup: a dissimilar tail drawer must be dropped");

    let forward = coord
        .recall_scored(
            &h,
            union_best_rrf(&query, &[(&dense_key, 1.0)], &[&dense_key]),
            NOW + 1001,
        )
        .expect("recall forward");
    let suppress = coord
        .recall_scored(
            &h,
            union_best_rrf(&query, &[(&dense_key, -1.0)], &[&dense_key]),
            NOW + 1002,
        )
        .expect("recall suppress");

    assert!(
        has_dense_provenance(&forward, &dropped),
        "anti-similar+forward must give the dissimilar drawer dense provenance"
    );
    assert!(
        has_dense_provenance(&suppress, &dropped),
        "anti-similar+suppress still contributed (negative) mass to the dissimilar drawer"
    );
}
