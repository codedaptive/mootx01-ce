// codechi:test zit
//! Unit tests of `ResidentVectorArray`: slots and tombstones here, the model
//! run table in `partitions`.

use super::*;
use crate::engine::payload::VectorKind;

#[test]
fn empty_array_has_zero_count() {
    let arr = ResidentVectorArray::empty(VectorKind::Binary, 32);
    assert_eq!(arr.count, 0);
    assert!(arr.keys.is_empty());
}

#[test]
fn tombstone_bit_set_and_check() {
    let mut arr = ResidentVectorArray::empty(VectorKind::Binary, 32);
    arr.count = 3;
    arr.tombstones = vec![0u64]; // one u64 word covers 64 slots
    // Slot 1: set bit 1
    arr.tombstones[0] |= 1 << 1;
    assert!(!arr.is_tombstoned(0));
    assert!(arr.is_tombstoned(1));
    assert!(!arr.is_tombstoned(2));
}

fn key_of(item: &str, model: &str) -> VectorRecordKey {
    VectorRecordKey::new(item, 0, model, "1")
}

/// A key list in slot order: (item, model) pairs.
fn keys_of(slots: &[(&str, &str)]) -> Vec<VectorRecordKey> {
    slots.iter().map(|(i, m)| key_of(i, m)).collect()
}

fn array_of(keys: Vec<VectorRecordKey>) -> ResidentVectorArray {
    let count = keys.len();
    ResidentVectorArray {
        kind: VectorKind::Binary,
        stride: 32,
        count,
        storage: (0..count).flat_map(|i| vec![i as u8; 32]).collect(),
        model_partitions: ResidentVectorArray::build_partitions(&keys),
        keys,
        tombstones: vec![0u64; (count + 63) / 64],
    }
}

mod partitions;
