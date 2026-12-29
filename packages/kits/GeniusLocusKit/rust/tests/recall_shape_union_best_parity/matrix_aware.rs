// codechi:test zit
// (d)-(e): RecallShape in the unionBest matrixAware weighted-column score.

use std::collections::HashMap;

use super::support::{shape, union_best_matrix, MINILM_ID, MPNET_ID, NOW};
use super::{two_provider_estate, QUERY};

// (d) a fixed-lane exclusion (bm25=0) zeroes bm25's column in the unionBest
//     matrixAware weighted-column score — the fused result must change.
#[test]
fn fixed_lane_bm25_exclusion_in_union_best() {
    let (coord, h, _) = two_provider_estate();

    let neutral = coord
        .recall_scored(&h, union_best_matrix(QUERY, None), NOW + 2)
        .expect("recall neutral");
    let exclude_bm25 = coord
        .recall_scored(
            &h,
            union_best_matrix(QUERY, Some(shape(&[("bm25", 0.0)]))),
            NOW + 3,
        )
        .expect("recall exclude bm25");

    let neutral_by_id: HashMap<&String, f32> =
        neutral.hits.iter().map(|hh| (&hh.id, hh.score.final_score)).collect();
    let mut saw_change = false;
    for hh in &exclude_bm25.hits {
        if let Some(before) = neutral_by_id.get(&hh.id) {
            if (*before - hh.score.final_score).abs() > f32::EPSILON {
                saw_change = true;
            }
        }
    }
    let order_changed: Vec<&String> = exclude_bm25.hits.iter().map(|hh| &hh.id).collect();
    let neutral_order: Vec<&String> = neutral.hits.iter().map(|hh| &hh.id).collect();
    assert!(
        saw_change || order_changed != neutral_order,
        "excluding the bm25 column must change the unionBest fused scores or order"
    );
}

// (e) nil shape and an explicit all-ones shape are byte-identical in unionBest
//     (matrixAware column path + dense consensus path) — the back-compat contract.
#[test]
fn nil_shape_equals_all_ones_in_union_best() {
    let (coord, h, _) = two_provider_estate();
    let ones = shape(&[
        ("locus", 1.0),
        ("bm25", 1.0),
        ("hamming", 1.0),
        ("dense", 1.0),
        (&format!("dense:{MINILM_ID}"), 1.0),
        (&format!("dense:{MPNET_ID}"), 1.0),
    ]);

    let nil_result = coord
        .recall_scored(&h, union_best_matrix(QUERY, None), NOW + 2)
        .expect("recall nil");
    let ones_result = coord
        .recall_scored(&h, union_best_matrix(QUERY, Some(ones)), NOW + 3)
        .expect("recall ones");

    let nil_ids: Vec<&String> = nil_result.hits.iter().map(|hh| &hh.id).collect();
    let ones_ids: Vec<&String> = ones_result.hits.iter().map(|hh| &hh.id).collect();
    assert_eq!(
        nil_ids, ones_ids,
        "all-ones shape must produce the same unionBest id order as nil shape"
    );
    for (a, b) in nil_result.hits.iter().zip(ones_result.hits.iter()) {
        assert_eq!(a.id, b.id);
        assert_eq!(
            a.score.final_score, b.score.final_score,
            "unionBest fused final must be byte-identical at all-ones; {}: nil={} ones={}",
            a.id, a.score.final_score, b.score.final_score
        );
        assert_eq!(
            a.score.dense, b.score.dense,
            "unionBest dense column must be byte-identical at all-ones; {}: nil={} ones={}",
            a.id, a.score.dense, b.score.dense
        );
    }
}
