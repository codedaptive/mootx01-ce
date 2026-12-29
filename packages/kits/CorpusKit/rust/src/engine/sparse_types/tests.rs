// codechi:test rit
// tests.rs: unit tests of the sparse and fusion types.

use super::*;
use std::collections::HashMap;

#[test]
fn impact_posting_round_trips() {
    let p = ImpactPosting::new("item-1", 42);
    assert_eq!(p.item_id, "item-1");
    assert_eq!(p.impact, 42);
}

#[test]
fn sparse_hit_round_trips() {
    let h = SparseHit::new("item-2", 0.75);
    assert_eq!(h.item_id, "item-2");
    assert!((h.impact - 0.75).abs() < 1e-6);
}

#[test]
fn fused_hit_empty_per_lane() {
    let h = FusedHit::new("item-3", 1.25);
    assert_eq!(h.item_id, "item-3");
    assert!((h.fused_score - 1.25).abs() < 1e-6);
    assert!(h.per_lane.is_empty());
}

#[test]
fn fused_hit_with_lanes() {
    let mut lanes = HashMap::new();
    lanes.insert(LaneTag::BinaryDense, 0.6);
    lanes.insert(LaneTag::Sparse, 0.4);
    let h = FusedHit::with_lanes("item-4", 1.0, lanes);
    assert_eq!(h.per_lane.len(), 2);
    assert!((h.per_lane[&LaneTag::BinaryDense] - 0.6).abs() < 1e-6);
}

#[test]
fn lane_tag_variants_exist() {
    // Verify the re-export covers all expected variants.
    let _tags = [
        LaneTag::BinaryDense,
        LaneTag::FloatDense,
        LaneTag::Sparse,
        LaneTag::LateInteraction,
    ];
}
