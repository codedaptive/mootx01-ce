// codechi:test zit
// (d): the graph and preference columns are live with a registered cache.

use std::sync::Arc;

use super::support::{
    finals, matrix_req, seed_matrix_tier, shape, ConstantGraphCache, ConstantPreferenceStore, NOW,
};
use super::two_drawer_estate;

// MARK: - (d) graph / preference columns are LIVE with a registered cache

/// With a constant GraphCache(0.8) registered, excluding the graph column
/// (weight 0) must change at least one fused final relative to the neutral (nil)
/// recall — the live column contributed mass that exclusion removes. Mirrors
/// Swift RecallShapeMatrixSteerTests.graphWeightZeroExcludesColumn. This is the
/// proof the Rust column is no longer hardcoded dark (cross-port RecallShape steering).
#[test]
fn graph_weight_zero_excludes_live_column() {
    let (mut coord, h, d1, d2) = two_drawer_estate();
    seed_matrix_tier(&mut coord, &h, &d1, &d2);
    coord.register_graph_cache(&h, Arc::new(ConstantGraphCache { score: 0.8 }));

    let neutral = coord.recall_scored(&h, matrix_req(None), NOW + 10).expect("neutral");
    let excluded = coord
        .recall_scored(&h, matrix_req(Some(shape(&[("graph", 0.0)]))), NOW + 11)
        .expect("excluded");

    let neutral_finals = finals(&neutral);
    let changed = excluded.hits.iter().any(|hit| {
        neutral_finals.get(&hit.id).is_some_and(|b| *b != hit.score.final_score)
    });
    assert!(
        changed,
        "excluding the live graph column (w=0) must change at least one fused final"
    );
}

/// With a constant PreferenceStore(0.9) registered, excluding the preference
/// column (weight 0) must change at least one fused final. Mirrors Swift
/// RecallShapeMatrixSteerTests.preferenceWeightZeroExcludesColumn.
#[test]
fn preference_weight_zero_excludes_live_column() {
    let (mut coord, h, d1, d2) = two_drawer_estate();
    seed_matrix_tier(&mut coord, &h, &d1, &d2);
    coord.register_preference_store(&h, Arc::new(ConstantPreferenceStore { score: 0.9 }));

    let neutral = coord.recall_scored(&h, matrix_req(None), NOW + 10).expect("neutral");
    let excluded = coord
        .recall_scored(&h, matrix_req(Some(shape(&[("preference", 0.0)]))), NOW + 11)
        .expect("excluded");

    let neutral_finals = finals(&neutral);
    let changed = excluded.hits.iter().any(|hit| {
        neutral_finals.get(&hit.id).is_some_and(|b| *b != hit.score.final_score)
    });
    assert!(
        changed,
        "excluding the live preference column (w=0) must change at least one fused final"
    );
}

/// Demotion vs exclusion are distinct: with a constant graph column, weight `-1`
/// SUBTRACTS the column mass while weight `0` merely drops it. For every drawer
/// present in both results, the suppressed (w<0) fused final must be at/below the
/// excluded (w=0) final, and at least one strictly below. Mirrors Swift
/// RecallShapeMatrixSteerTests.graphNegativeWeightSubtracts.
#[test]
fn graph_negative_weight_subtracts_live_column() {
    let (mut coord, h, d1, d2) = two_drawer_estate();
    seed_matrix_tier(&mut coord, &h, &d1, &d2);
    coord.register_graph_cache(&h, Arc::new(ConstantGraphCache { score: 0.8 }));

    let excluded = coord
        .recall_scored(&h, matrix_req(Some(shape(&[("graph", 0.0)]))), NOW + 10)
        .expect("excluded");
    let suppressed = coord
        .recall_scored(&h, matrix_req(Some(shape(&[("graph", -1.0)]))), NOW + 11)
        .expect("suppressed");

    let excluded_finals = finals(&excluded);
    let mut saw_strictly_lower = false;
    for hit in &suppressed.hits {
        if let Some(zero_final) = excluded_finals.get(&hit.id) {
            assert!(
                hit.score.final_score <= zero_final + 1e-6,
                "suppressed graph final must not exceed the excluded final; {}: w<0={} w0={}",
                hit.id, hit.score.final_score, zero_final
            );
            if hit.score.final_score < zero_final - 1e-6 {
                saw_strictly_lower = true;
            }
        }
    }
    assert!(
        saw_strictly_lower,
        "graph w=-1 must subtract mass — at least one drawer strictly below the w=0 final"
    );
}
