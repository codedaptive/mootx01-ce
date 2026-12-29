// codechi:test rit
use super::*;

// ─── fuse_scored: arbitrary N-lane ───────────────────────────────────────────

#[test]
fn fusion_n_lane_arbitrary_weights() {
    // Three lanes with equal weights.
    // item-x is rank 1 in all three → accumulates the most.
    // item-y is rank 2 in binaryDense + lateInteraction.
    // item-z is rank 2 in sparse only.
    let mut scored: HashMap<LaneTag, Vec<(String, f32)>> = HashMap::new();
    scored.insert(
        LaneTag::BinaryDense,
        vec![
            ("item-x".to_string(), 5.0),
            ("item-y".to_string(), 3.0),
        ],
    );
    scored.insert(
        LaneTag::Sparse,
        vec![
            ("item-x".to_string(), 4.0),
            ("item-z".to_string(), 2.0),
        ],
    );
    scored.insert(
        LaneTag::LateInteraction,
        vec![
            ("item-x".to_string(), 6.0),
            ("item-y".to_string(), 2.5),
        ],
    );
    let weights = {
        let mut m = HashMap::new();
        m.insert(LaneTag::BinaryDense, 1.0_f32);
        m.insert(LaneTag::Sparse, 1.0_f32);
        m.insert(LaneTag::LateInteraction, 1.0_f32);
        m
    };
    let hits = fuse_scored(&scored, &weights, 60.0);
    assert_eq!(hits.len(), 3, "three distinct items");
    assert_eq!(hits[0].item_id, "item-x", "item-x in all three lanes ranks first");

    // item-y is in two lanes at rank 2, item-z is in one lane at rank 2.
    // item-y score: 1/62 + 1/62 = 2/62; item-z score: 1/62 → y > z.
    let item_y = hits.iter().find(|h| h.item_id == "item-y").unwrap();
    let item_z = hits.iter().find(|h| h.item_id == "item-z").unwrap();
    assert!(
        item_y.fused_score > item_z.fused_score,
        "item-y (two lanes) beats item-z (one lane)"
    );
}

// ─── Tie-break ────────────────────────────────────────────────────────────────

#[test]
fn fusion_tie_break_item_id_ascending() {
    // Force identical fused scores by assigning the same rank in the same
    // lane to two items via the primary `fuse` entry point.
    let mut ranked: HashMap<LaneTag, Vec<(String, usize)>> = HashMap::new();
    ranked.insert(
        LaneTag::Sparse,
        vec![
            ("zzz-item".to_string(), 1),
            ("aaa-item".to_string(), 1),
        ],
    );
    let weights = {
        let mut m = HashMap::new();
        m.insert(LaneTag::Sparse, 1.0_f32);
        m
    };
    let hits = fuse(&ranked, None, &weights, 60.0);
    assert_eq!(hits.len(), 2);
    // Both have identical fused scores; tie-break = item_id ASC.
    assert_eq!(hits[0].item_id, "aaa-item");
    assert_eq!(hits[1].item_id, "zzz-item");
}

// ─── Per-lane scores ──────────────────────────────────────────────────────────

#[test]
fn fusion_per_lane_scores_flow_through() {
    let mut scored: HashMap<LaneTag, Vec<(String, f32)>> = HashMap::new();
    scored.insert(LaneTag::BinaryDense, vec![("item-p".to_string(), 9.0)]);
    scored.insert(LaneTag::Sparse, vec![("item-p".to_string(), 4.5)]);
    let weights = {
        let mut m = HashMap::new();
        m.insert(LaneTag::BinaryDense, 0.6_f32);
        m.insert(LaneTag::Sparse, 0.4_f32);
        m
    };
    let hits = fuse_scored(&scored, &weights, 60.0);
    assert_eq!(hits.len(), 1);
    let dense = hits[0].per_lane.get(&LaneTag::BinaryDense).copied().unwrap_or(0.0);
    let sparse = hits[0].per_lane.get(&LaneTag::Sparse).copied().unwrap_or(0.0);
    assert!((dense - 9.0).abs() < 1e-5, "dense raw score");
    assert!((sparse - 4.5).abs() < 1e-5, "sparse raw score");
}

// ─── Duplicate item in lane deduplicates to first (best-rank) occurrence ──

/// A lane list containing the same item_id twice must produce the same fused
/// score as a deduplicated list with that item appearing once. The second
/// occurrence must NOT double-count the RRF contribution.
#[test]
fn duplicate_item_in_lane_deduplicates_to_first_occurrence() {
    let mut with_duplicate: HashMap<LaneTag, Vec<(String, usize)>> = HashMap::new();
    with_duplicate.insert(
        LaneTag::Sparse,
        vec![
            ("item-x".to_string(), 1),
            ("item-x".to_string(), 2), // duplicate; must be ignored
        ],
    );
    let mut without_duplicate: HashMap<LaneTag, Vec<(String, usize)>> = HashMap::new();
    without_duplicate.insert(
        LaneTag::Sparse,
        vec![("item-x".to_string(), 1)],
    );
    let weights = {
        let mut m = HashMap::new();
        m.insert(LaneTag::Sparse, 1.0_f32);
        m
    };
    let hits_dup    = fuse(&with_duplicate,    None, &weights, 60.0);
    let hits_no_dup = fuse(&without_duplicate, None, &weights, 60.0);

    assert_eq!(hits_dup.len(), 1, "item-x deduped to one result");
    assert_eq!(hits_no_dup.len(), 1);
    let eps = 1e-6_f32;
    assert!(
        (hits_dup[0].fused_score - hits_no_dup[0].fused_score).abs() < eps,
        "fused score with duplicate ({}) must equal score without duplicate ({})",
        hits_dup[0].fused_score, hits_no_dup[0].fused_score
    );
}
