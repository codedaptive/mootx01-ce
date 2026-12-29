// codechi:test zit
use super::*;

#[test]
fn empty_matrix_zero_counts() {
    let o = MatrixO::new();
    let k = CooccurrenceKey::new(0, 0, 0, 0);
    assert_eq!(o.count(k), 0);
    assert_eq!(o.entry_count(), 0);
}

#[test]
fn increment_and_query() {
    let mut o = MatrixO::new();
    let k = CooccurrenceKey::new(3, 2, 5, 4);
    o.increment(k, 5);
    assert_eq!(o.count(k), 5);
    o.increment(k, -3);
    assert_eq!(o.count(k), 2);
    o.increment(k, -2);
    assert_eq!(o.count(k), 0);
    assert_eq!(o.entry_count(), 0); // dropped when zero
}

#[test]
fn apply_row_diagonal_and_pairs() {
    let mut o = MatrixO::new();
    // Two fields with values: field 0 = value 1, field 5 = value 3.
    let pairs = vec![(0u8, 1u8), (5u8, 3u8)];
    o.apply_row(1, &pairs);
    // Four cells expected: (0,1)x(0,1), (0,1)x(5,3),
    // (5,3)x(0,1), (5,3)x(5,3).
    assert_eq!(o.entry_count(), 4);
    assert_eq!(o.count(CooccurrenceKey::new(0, 1, 0, 1)), 1);
    assert_eq!(o.count(CooccurrenceKey::new(0, 1, 5, 3)), 1);
    assert_eq!(o.count(CooccurrenceKey::new(5, 3, 0, 1)), 1);
    assert_eq!(o.count(CooccurrenceKey::new(5, 3, 5, 3)), 1);
}

#[test]
fn apply_row_inverse_clears() {
    let mut o = MatrixO::new();
    let pairs = vec![(0u8, 1u8), (5u8, 3u8)];
    o.apply_row(1, &pairs);
    o.apply_row(-1, &pairs);
    assert_eq!(o.entry_count(), 0);
    assert_eq!(o.total_count(), 0);
}

#[test]
fn entries_sorted_by_packed_key() {
    let mut o = MatrixO::new();
    o.increment(CooccurrenceKey::new(5, 3, 5, 3), 1);
    o.increment(CooccurrenceKey::new(0, 1, 0, 1), 1);
    o.increment(CooccurrenceKey::new(5, 3, 0, 1), 1);
    let packed: Vec<u32> = o.entries().iter().map(|e| e.0.packed()).collect();
    let mut sorted = packed.clone();
    sorted.sort();
    assert_eq!(packed, sorted);
}

fn wire(keys: &[u32]) -> Vec<u8> {
    let mut bytes = (keys.len() as u32).to_le_bytes().to_vec();
    for key in keys {
        bytes.extend_from_slice(&key.to_le_bytes());
        bytes.extend_from_slice(&1i64.to_le_bytes());
    }
    bytes
}

#[test]
fn wire_field_out_of_range() {
    for key in [64u32 << 24, 64 << 16, 64 << 8, 64] {
        assert_eq!(MatrixO::read_wire(&wire(&[key])).unwrap_err(), MatrixWireError::FieldOutOfRange);
    }
}

#[test]
fn wire_unsorted_keys() {
    assert_eq!(MatrixO::read_wire(&wire(&[1, 0])).unwrap_err(), MatrixWireError::UnsortedKeys);
}

#[test]
fn wire_duplicate_key() {
    assert_eq!(MatrixO::read_wire(&wire(&[1, 1])).unwrap_err(), MatrixWireError::DuplicateKey);
}

#[test]
fn wire_length_mismatch() {
    let valid = wire(&[1]);
    let mut long = valid.clone();
    long.push(0);
    for bytes in [vec![], vec![0, 0, 0], valid[..valid.len() - 1].to_vec(), long, vec![0xFF; 4]] {
        assert_eq!(MatrixO::read_wire(&bytes).unwrap_err(), MatrixWireError::LengthMismatch);
    }
}

#[test]
fn wire_permitted_values() {
    assert_eq!(MatrixO::read_wire(&[0; 4]).unwrap(), MatrixO::new());
    let mut bytes = wire(&[0x3F3F3F3F]);
    bytes[8..16].fill(0);
    let matrix = MatrixO::read_wire(&bytes).unwrap();
    assert_eq!(matrix.entry_count(), 1);
    assert_eq!(matrix.entries()[0].1, 0);
}

#[test]
fn wire_round_trip() {
    let mut o = MatrixO::new();
    o.increment(CooccurrenceKey::new(0, 1, 5, 3), 42);
    o.increment(CooccurrenceKey::new(10, 5, 20, 4), -17);
    let mut bytes = Vec::new();
    o.write_wire(&mut bytes);
    let back = MatrixO::read_wire(&bytes).unwrap();
    assert_eq!(back, o);
}
