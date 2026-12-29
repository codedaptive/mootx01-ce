// codechi:test zit
use super::*;

#[test]
fn value_round_trip() {
    let mut t = ThreeDBitTensor::new(8);
    t.set_value(3, 12, 0b101010);
    assert_eq!(t.value_at(3, 12), 42);
    // Unset cells read zero.
    assert_eq!(t.value_at(0, 0), 0);
    assert_eq!(t.value_at(3, 11), 0);
}

#[test]
fn bit_level_access() {
    let mut t = ThreeDBitTensor::new(4);
    t.set_bit(1, 5, 2, true);
    assert!(t.bit_set(1, 5, 2));
    assert!(!t.bit_set(1, 5, 0));
    assert_eq!(t.value_at(1, 5), 0b100);
    t.set_bit(1, 5, 2, false);
    assert!(!t.bit_set(1, 5, 2));
}

#[test]
fn scan_field_equals() {
    let mut t = ThreeDBitTensor::new(10);
    t.set_value(2, 7, 33);
    t.set_value(5, 7, 33);
    t.set_value(8, 7, 7);
    let mask = t.scan_field_equals(7, 33);
    assert_eq!(t.enumerate_matches(&mask), vec![2, 5]);
}

#[test]
fn scan_no_match() {
    let mut t = ThreeDBitTensor::new(4);
    t.set_value(0, 0, 1);
    let mask = t.scan_field_equals(0, 63);
    assert!(t.enumerate_matches(&mask).is_empty());
}

// Each slice holds row_count * 36 bits, packed LSB-first, so it is
// ceil(row_count * 36 / 8) bytes. Six slices, one per bit position.
#[test]
fn slice_byte_lengths_for_small_row_counts() {
    // (rows, bytes per slice): 36 bits -> 5, 72 -> 9, 288 -> 36, 108 -> 14.
    for (rows, bytes_per_slice) in [(1usize, 5usize), (2, 9), (8, 36), (3, 14)] {
        let t = ThreeDBitTensor::new(rows);
        assert_eq!(t.row_count, rows);
        assert_eq!(t.slices.len(), ThreeDBitTensor::BITS_PER_FIELD);
        for slice in &t.slices {
            assert_eq!(slice.len(), bytes_per_slice, "rows = {rows}");
        }
        assert_eq!(t.byte_size(), 6 * bytes_per_slice, "rows = {rows}");
    }
}

// A scan mask holds one bit per row, packed into ceil(row_count / 8) bytes.
#[test]
fn scan_mask_byte_lengths_for_small_row_counts() {
    for rows in [1usize, 2, 3, 8] {
        let t = ThreeDBitTensor::new(rows);
        assert_eq!(t.scan_field_equals(0, 0).len(), 1, "rows = {rows}");
    }
}

// reserve_capacity zero-extends every slice and keeps existing cells.
#[test]
fn reserve_capacity_grows_slices_and_preserves_cells() {
    let mut t = ThreeDBitTensor::new(2);
    t.set_value(1, 35, 63);
    t.reserve_capacity(8);
    assert_eq!(t.row_count, 8);
    for slice in &t.slices {
        assert_eq!(slice.len(), 36);
    }
    assert_eq!(t.byte_size(), 216);
    assert_eq!(t.value_at(1, 35), 63);
    assert_eq!(t.value_at(7, 0), 0);
    // Shrinking request is a no-op.
    t.reserve_capacity(1);
    assert_eq!(t.row_count, 8);
}
