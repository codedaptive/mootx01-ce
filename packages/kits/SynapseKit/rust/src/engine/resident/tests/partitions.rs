// codechi:test zit
//! Unit tests of the model run table and `model_major_order`.

use super::*;

#[test]
fn build_partitions_coalesces_neighbours_of_one_model() {
    let keys = keys_of(&[("a", "m1"), ("b", "m1"), ("c", "m2"), ("d", "m1"), ("e", "m1")]);
    assert_eq!(
        ResidentVectorArray::build_partitions(&keys),
        vec![
            ModelPartitionEntry::new("m1", 0, 2),
            ModelPartitionEntry::new("m2", 2, 3),
            ModelPartitionEntry::new("m1", 3, 5),
        ]
    );
    assert!(ResidentVectorArray::build_partitions(&[]).is_empty());
}

/// Extending the table for appended slots gives the table a rebuild gives,
/// whether the appended slots continue the last run or open new ones.
#[test]
fn extend_partitions_equals_build_partitions() {
    let keys = keys_of(&[
        ("a", "m1"), ("b", "m1"), ("c", "m2"), ("d", "m2"), ("e", "m1"), ("f", "m3"), ("g", "m3"),
    ]);
    for start in 0..=keys.len() {
        let mut runs = ResidentVectorArray::build_partitions(&keys[..start]);
        ResidentVectorArray::extend_partitions(&mut runs, &keys, start);
        assert_eq!(runs, ResidentVectorArray::build_partitions(&keys), "extended from {start}");
    }
}

/// A model's runs are its slots, in slot order, and nothing else.
#[test]
fn model_runs_cover_exactly_the_models_slots() {
    let arr = array_of(keys_of(&[
        ("a", "m1"), ("b", "m1"), ("c", "m2"), ("d", "m1"), ("e", "m3"), ("f", "m3"),
    ]));
    assert_eq!(arr.model_runs("m1").collect::<Vec<_>>(), vec![0..2, 3..4]);
    assert_eq!(arr.model_runs("m2").collect::<Vec<_>>(), vec![2..3]);
    assert_eq!(arr.model_runs("m3").collect::<Vec<_>>(), vec![4..6]);
    assert_eq!(arr.model_runs("absent").count(), 0);
    assert_eq!(arr.model_scan_slot_count("m1"), 3);
    assert_eq!(arr.model_scan_slot_count("absent"), 0);
    let total: usize = ["m1", "m2", "m3"].iter().map(|m| arr.model_scan_slot_count(m)).sum();
    assert_eq!(total, arr.count, "no slot is in two models' scans");
}

/// The model order is stable: equal models keep their relative order.
#[test]
fn model_major_order_is_stable_by_model() {
    let items = ["b1", "a1", "b2", "a2", "c1", "a3"];
    let order = model_major_order(&items, |s| &s[..1]);
    let grouped: Vec<&str> = order.iter().map(|&i| items[i]).collect();
    assert_eq!(grouped, vec!["a1", "a2", "a3", "b1", "b2", "c1"]);
}

/// Model IDs order by their UTF-8 bytes, the order the Swift port writes
/// by hand (Swift's own String order is by canonical equivalence): the
/// ANGSTROM SIGN (U+212B, bytes E2 84 AB) sorts after U+00D0 (C3 90).
#[test]
fn model_major_order_compares_model_ids_by_utf8_bytes() {
    let items = ["\u{212B}", "\u{d0}"];
    let order = model_major_order(&items, |s| &s[..]);
    let grouped: Vec<&str> = order.iter().map(|&i| items[i]).collect();
    assert_eq!(grouped, vec!["\u{d0}", "\u{212B}"]);
}

/// Compaction drops tombstoned slots and groups the rest: one run per
/// model, keys ordered within the model, tombstones clear.
#[test]
fn compacted_groups_live_slots_by_model() {
    let mut arr = array_of(keys_of(&[
        ("a", "m2"), ("a", "m1"), ("b", "m2"), ("b", "m1"), ("c", "m2"), ("c", "m1"),
    ]));
    arr.tombstones[0] |= 1 << 2; // ("b", "m2")
    let packed = arr.compacted();
    assert_eq!(packed.count, 5);
    assert_eq!(packed.live_count(), 5);
    assert_eq!(
        packed.keys.iter().map(|k| (k.item_id.as_str(), k.model_id.as_str())).collect::<Vec<_>>(),
        vec![("a", "m1"), ("b", "m1"), ("c", "m1"), ("a", "m2"), ("c", "m2")]
    );
    assert_eq!(packed.model_partitions.len(), 2);
    // Slot bytes travelled with their keys (slot i of `arr` was filled with byte i).
    assert_eq!(packed.vector_bytes(0), &[1u8; 32]);
    assert_eq!(packed.vector_bytes(3), &[0u8; 32]);
    assert_eq!(packed.vector_bytes(4), &[4u8; 32]);
}

/// Fragmentation needs both many runs and a high run density.
#[test]
fn is_fragmented_needs_many_runs_and_a_dense_run_table() {
    // Alternating models: one run per slot.
    let alternating = |n: usize| {
        array_of((0..n).map(|i| key_of(&format!("i{i}"), if i % 2 == 0 { "m1" } else { "m2" })).collect())
    };
    assert!(!alternating(MODEL_RUN_FLOOR).is_fragmented(), "at the floor");
    assert!(alternating(MODEL_RUN_FLOOR + 1).is_fragmented(), "above the floor and dense");
    // The same run count in a large array is not dense enough to matter.
    let mut sparse_keys: Vec<VectorRecordKey> = Vec::new();
    for i in 0..(MODEL_RUN_FLOOR + 1) * MODEL_RUN_SLOTS_PER_RUN * 4 {
        let model = if i < (MODEL_RUN_FLOOR + 1) * 2 && i % 2 == 1 { "m2" } else { "m1" };
        sparse_keys.push(key_of(&format!("i{i}"), model));
    }
    let sparse = array_of(sparse_keys);
    assert!(sparse.model_partitions.len() > MODEL_RUN_FLOOR);
    assert!(!sparse.is_fragmented());
}
