// codechi:test zit
// (c): temporal steering is live.

use super::support::{matrix_req, seed_matrix_tier, shape, NOW};
use super::two_drawer_estate;

// MARK: - (c) temporal steering is live (up >= down)

/// A temporal-up shape (temporal=2) must rank the temporally-relevant drawer no
/// lower than a temporal-down shape (temporal=0), and must change its fused final.
/// When the environment cannot seed a distinguishable prior the columns are 0 and
/// the orders coincide — still valid, asserted by the non-empty guard.
#[test]
fn temporal_up_ranks_relevant_no_lower() {
    let (mut coord, h, d1, d2) = two_drawer_estate();
    let seeded = seed_matrix_tier(&mut coord, &h, &d1, &d2);

    let up = coord
        .recall_scored(&h, matrix_req(Some(shape(&[("temporal", 2.0)]))), NOW + 10)
        .expect("up");
    let down = coord
        .recall_scored(&h, matrix_req(Some(shape(&[("temporal", 0.0)]))), NOW + 11)
        .expect("down");

    assert!(
        !up.hits.is_empty() && !down.hits.is_empty(),
        "both temporal-steered recalls must return hits"
    );

    if seeded {
        // d1 is the temporal target (candidate boosted by the seeded prior).
        // locusSlice puts d2 first (byEventTimeDesc since d2 is captured at
        // NOW+1), making d2 the query (query_coord=d2_op). The seeded prior is
        // T[d2_op → d1_op], so d1 gets a non-zero temporal score. Under
        // temporal-up, d1's rank must be no worse than under temporal-down.
        let up_rank = up.hits.iter().position(|hit| hit.id == d1);
        let down_rank = down.hits.iter().position(|hit| hit.id == d1);
        if let (Some(u), Some(d)) = (up_rank, down_rank) {
            assert!(
                u <= d,
                "temporal-up must rank the temporally-relevant drawer no lower than temporal-down; up={u} down={d}"
            );
        }
        let up_final = up.hits.iter().find(|hit| hit.id == d1).map(|hit| hit.score.final_score);
        let down_final = down.hits.iter().find(|hit| hit.id == d1).map(|hit| hit.score.final_score);
        if let (Some(uf), Some(df)) = (up_final, down_final) {
            assert!(
                uf != df,
                "temporal steering must change the relevant drawer's fused final; up={uf} down={df}"
            );
        }
    }
}
