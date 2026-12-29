// codechi:test zit
use super::*;

#[test]
fn lag_bucket_boundaries() {
    assert_eq!(MatrixT::lag_bucket(0), None);
    assert_eq!(MatrixT::lag_bucket(1), Some(0));
    assert_eq!(MatrixT::lag_bucket(2), Some(1));
    assert_eq!(MatrixT::lag_bucket(3), Some(1));
    assert_eq!(MatrixT::lag_bucket(4), Some(2));
    assert_eq!(MatrixT::lag_bucket(15), Some(3));
    assert_eq!(MatrixT::lag_bucket(16), Some(4));
    assert_eq!(MatrixT::lag_bucket(127), Some(6));
    assert_eq!(MatrixT::lag_bucket(128), Some(7));
    assert_eq!(MatrixT::lag_bucket(255), Some(7));
    assert_eq!(MatrixT::lag_bucket(256), None);
    assert_eq!(MatrixT::lag_bucket(1000), None);
}

#[test]
fn apply_pair_creates_cross_product() {
    let mut t = MatrixT::new();
    let a = vec![(0u8, 1u8), (5u8, 3u8)];
    let b = vec![(2u8, 0u8)];
    t.apply_pair(1, &a, &b, 10); // lag minutes = 10 → bucket 3
    assert_eq!(t.entry_count(), 2);
    assert_eq!(
        t.count(CausalityKey::new(0, 1, 2, 0, 3)),
        1
    );
    assert_eq!(
        t.count(CausalityKey::new(5, 3, 2, 0, 3)),
        1
    );
}

#[test]
fn apply_pair_out_of_range_is_noop() {
    let mut t = MatrixT::new();
    let a = vec![(0u8, 1u8)];
    let b = vec![(2u8, 0u8)];
    t.apply_pair(1, &a, &b, 300);
    assert_eq!(t.entry_count(), 0);
    t.apply_pair(1, &a, &b, 0);
    assert_eq!(t.entry_count(), 0);
}

#[test]
fn asymmetric_storage() {
    let mut t = MatrixT::new();
    let key_ab = CausalityKey::new(0, 1, 5, 3, 2);
    let key_ba = CausalityKey::new(5, 3, 0, 1, 2);
    t.increment(key_ab, 3);
    assert_eq!(t.count(key_ab), 3);
    assert_eq!(t.count(key_ba), 0); // distinct cell
}

fn wire(keys: &[u64]) -> Vec<u8> {
    let mut bytes = (keys.len() as u32).to_le_bytes().to_vec();
    for key in keys {
        bytes.extend_from_slice(&key.to_le_bytes());
        bytes.extend_from_slice(&1i64.to_le_bytes());
    }
    bytes
}

#[test]
fn wire_field_out_of_range() {
    for key in [64u64 << 56, 64 << 48, 64 << 40, 64 << 32, 8 << 24] {
        assert_eq!(MatrixT::read_wire(&wire(&[key])).unwrap_err(), MatrixWireError::FieldOutOfRange);
    }
}

#[test]
fn wire_unsorted_keys() {
    assert_eq!(MatrixT::read_wire(&wire(&[1 << 24, 0])).unwrap_err(), MatrixWireError::UnsortedKeys);
}

#[test]
fn wire_duplicate_key() {
    // Different wire keys can decode to the same key: bits 0–23 are reserved.
    for keys in [[0, 0], [0, 1], [1, 0]] {
        assert_eq!(MatrixT::read_wire(&wire(&keys)).unwrap_err(), MatrixWireError::DuplicateKey);
    }
}

#[test]
fn wire_length_mismatch() {
    let valid = wire(&[0]);
    let mut long = valid.clone();
    long.push(0);
    for bytes in [vec![], vec![0, 0, 0], valid[..valid.len() - 1].to_vec(), long, vec![0xFF; 4]] {
        assert_eq!(MatrixT::read_wire(&bytes).unwrap_err(), MatrixWireError::LengthMismatch);
    }
}

#[test]
fn wire_permitted_values() {
    assert_eq!(MatrixT::read_wire(&[0; 4]).unwrap(), MatrixT::new());
    let mut bytes = wire(&[0x3F3F3F3F07FFFFFF]);
    bytes[12..20].fill(0);
    let matrix = MatrixT::read_wire(&bytes).unwrap();
    assert_eq!(matrix.entry_count(), 1);
    assert_eq!(matrix.entries()[0].0.packed(), 0x3F3F3F3F07000000);
    assert_eq!(matrix.entries()[0].1, 0);
}

#[test]
fn wire_round_trip() {
    let mut t = MatrixT::new();
    t.increment(CausalityKey::new(0, 1, 2, 3, 0), 42);
    t.increment(CausalityKey::new(10, 5, 20, 4, 7), -17);
    let mut bytes = Vec::new();
    t.write_wire(&mut bytes);
    let back = MatrixT::read_wire(&bytes).unwrap();
    assert_eq!(back, t);
}
