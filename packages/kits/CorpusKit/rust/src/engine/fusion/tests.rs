// codechi:test rit
// tests.rs: unit tests of Reciprocal Rank Fusion.

use super::*;
use crate::engine::sparse_types::LaneTag;
use std::collections::HashMap;

fn make_weights(v: f32, k: f32) -> HashMap<LaneTag, f32> {
    let mut m = HashMap::new();
    m.insert(LaneTag::BinaryDense, v);
    m.insert(LaneTag::Sparse, k);
    m
}

// ── fuse_scored: single lane ──────────────────────────────────────

#[test]
fn single_lane_score_order_preserved() {
    // One lane with three items already sorted. Fusion of a single
    // lane should preserve the input order (score DESC → rank 1,2,3
    // → higher rrf contribution to earlier items).
    let mut scored: HashMap<LaneTag, Vec<(String, f32)>> = HashMap::new();
    scored.insert(
        LaneTag::Sparse,
        vec![
            ("item-a".to_string(), 3.0),
            ("item-b".to_string(), 2.0),
            ("item-c".to_string(), 1.0),
        ],
    );
    let weights = {
        let mut m = HashMap::new();
        m.insert(LaneTag::Sparse, 1.0_f32);
        m
    };
    let hits = fuse_scored(&scored, &weights, 60.0);
    assert_eq!(hits.len(), 3);
    // item-a had rank 1 → highest RRF → should be first.
    assert_eq!(hits[0].item_id, "item-a");
    assert_eq!(hits[1].item_id, "item-b");
    assert_eq!(hits[2].item_id, "item-c");
}

// ── fuse_scored: two lanes ────────────────────────────────────────

#[test]
fn two_lane_fusion_merges_hits() {
    // item-a is rank 1 in vector lane only.
    // item-b is rank 1 in keyword lane only.
    // item-c appears in both at rank 2 — should score highest.
    let mut scored: HashMap<LaneTag, Vec<(String, f32)>> = HashMap::new();
    scored.insert(
        LaneTag::BinaryDense,
        vec![
            ("item-a".to_string(), 10.0),
            ("item-c".to_string(), 5.0),
        ],
    );
    scored.insert(
        LaneTag::Sparse,
        vec![
            ("item-b".to_string(), 8.0),
            ("item-c".to_string(), 4.0),
        ],
    );
    let weights = make_weights(0.6, 0.4);
    let hits = fuse_scored(&scored, &weights, 60.0);

    // item-c is in both lanes at rank 2, so it accumulates from both.
    // item-a is rank 1 in vector (0.6/61 ≈ 0.009836).
    // item-b is rank 1 in keyword (0.4/61 ≈ 0.006557).
    // item-c: 0.6/62 + 0.4/62 = 1.0/62 ≈ 0.016129 — highest.
    let top_id = &hits[0].item_id;
    assert_eq!(top_id, "item-c", "item-c accumulates from both lanes");
    assert_eq!(hits.len(), 3);
}

// ── tie-break ─────────────────────────────────────────────────────

#[test]
fn tie_break_by_item_id_ascending() {
    // Two items with identical fused scores — tie-break is item_id ASC.
    let mut scored: HashMap<LaneTag, Vec<(String, f32)>> = HashMap::new();
    scored.insert(
        LaneTag::Sparse,
        vec![
            ("zzz-item".to_string(), 1.0),
            ("aaa-item".to_string(), 1.0),
        ],
    );
    // Identical scores → identical ranks (1 and 2) but different
    // items. To produce a true tie we need both at rank 1 — use two
    // separate lanes each with the same single item at rank 1.
    // Simpler: use fuse() directly with identical fused scores.
    let mut ranked: HashMap<LaneTag, Vec<(String, usize)>> = HashMap::new();
    ranked.insert(
        LaneTag::Sparse,
        vec![("zzz-item".to_string(), 1), ("aaa-item".to_string(), 1)],
    );
    let weights = {
        let mut m = HashMap::new();
        m.insert(LaneTag::Sparse, 1.0_f32);
        m
    };
    let hits = fuse(&ranked, None, &weights, 60.0);
    assert_eq!(hits.len(), 2);
    // Both have identical fused scores (weight/61, as rank=1, rrf_k=60); tie-break = item_id ASC.
    assert_eq!(hits[0].item_id, "aaa-item");
    assert_eq!(hits[1].item_id, "zzz-item");
}

// ── per_lane breakdown ────────────────────────────────────────────

#[test]
fn per_lane_scores_populated() {
    let mut scored: HashMap<LaneTag, Vec<(String, f32)>> = HashMap::new();
    scored.insert(
        LaneTag::BinaryDense,
        vec![("item-x".to_string(), 7.0)],
    );
    scored.insert(
        LaneTag::Sparse,
        vec![("item-x".to_string(), 3.5)],
    );
    let weights = make_weights(0.6, 0.4);
    let hits = fuse_scored(&scored, &weights, 60.0);
    assert_eq!(hits.len(), 1);
    let h = &hits[0];
    assert_eq!(h.item_id, "item-x");
    let vd = h.per_lane.get(&LaneTag::BinaryDense).copied().unwrap_or(0.0);
    let sp = h.per_lane.get(&LaneTag::Sparse).copied().unwrap_or(0.0);
    assert!((vd - 7.0).abs() < 1e-5, "binary dense raw score");
    assert!((sp - 3.5).abs() < 1e-5, "sparse raw score");
}

// ── empty inputs ──────────────────────────────────────────────────

#[test]
fn empty_lanes_returns_empty() {
    let ranked: HashMap<LaneTag, Vec<(String, usize)>> = HashMap::new();
    let weights: HashMap<LaneTag, f32> = HashMap::new();
    let hits = fuse(&ranked, None, &weights, 60.0);
    assert!(hits.is_empty());
}

#[test]
fn zero_weight_lane_contributes_no_score() {
    // A lane with weight 0 still appears in per_lane but adds
    // nothing to the fused score, so a zero-weight-only corpus
    // returns items with fused_score == 0.
    let mut ranked: HashMap<LaneTag, Vec<(String, usize)>> = HashMap::new();
    ranked.insert(LaneTag::Sparse, vec![("item-z".to_string(), 1)]);
    let weights = {
        let mut m = HashMap::new();
        m.insert(LaneTag::Sparse, 0.0_f32);
        m
    };
    let hits = fuse(&ranked, None, &weights, 60.0);
    assert_eq!(hits.len(), 1);
    assert!((hits[0].fused_score).abs() < 1e-10);
}

// ── rrf_k parameter ───────────────────────────────────────────────

#[test]
fn rrf_k_zero_amplifies_rank1() {
    // rrf_k near 0 (0.01): score ≈ weight/rank, making rank-1 weight
    // times more relevant than rank-2. With rrf_k=60 (default) the
    // difference is smaller. Verifies the parameter flows through.
    let mut scored: HashMap<LaneTag, Vec<(String, f32)>> = HashMap::new();
    scored.insert(
        LaneTag::Sparse,
        vec![("a".to_string(), 2.0), ("b".to_string(), 1.0)],
    );
    let weights = {
        let mut m = HashMap::new();
        m.insert(LaneTag::Sparse, 1.0_f32);
        m
    };
    let hits_large_k = fuse_scored(&scored, &weights, 60.0);
    let hits_small_k = fuse_scored(&scored, &weights, 0.01);

    // In both cases item "a" (rank 1) should beat item "b" (rank 2).
    assert_eq!(hits_large_k[0].item_id, "a");
    assert_eq!(hits_small_k[0].item_id, "a");

    // The ratio score_a/score_b should be larger for small rrf_k
    // because rank-1 dominates more.
    let ratio_large = hits_large_k[0].fused_score / hits_large_k[1].fused_score;
    let ratio_small = hits_small_k[0].fused_score / hits_small_k[1].fused_score;
    assert!(ratio_small > ratio_large, "smaller rrf_k amplifies rank-1 advantage");
}
