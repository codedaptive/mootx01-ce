// codechi:test zit
// Over 150 lines: row_bitmaps's whole test module, kept in one file so test IDs stay row_bitmaps::tests::<name>.

use super::*;

// --- RowBitmaps ---

#[test]
fn zero_constant() {
    assert_eq!(RowBitmaps::ZERO, RowBitmaps { adjective: 0, operational: 0, provenance: 0 });
}

#[test]
fn layout_constants() {
    assert_eq!(RowBitmaps::FIELD_COUNT, 36);
    assert_eq!(RowBitmaps::BITS_PER_FIELD, 6);
    assert_eq!(RowBitmaps::FIELDS_PER_BITMAP, 12);
    assert_eq!(RowBitmaps::TOTAL_BITS, 216);
    assert_eq!(RowBitmaps::FIELD_VALUE_MASK, 0x3F);
}

#[test]
fn field_extracts_adjective_fields() {
    // Set adjective field 0 to value 0b101010 (42).
    let rb = RowBitmaps::new(42, 0, 0);
    assert_eq!(rb.field(0), 42);
    // Fields 1..11 in adjective are zero.
    for i in 1..12 {
        assert_eq!(rb.field(i), 0, "field {i} should be 0");
    }
}

#[test]
fn field_extracts_operational_fields() {
    // Set operational field 0 (grid index 12) to value 7.
    let rb = RowBitmaps::new(0, 7, 0);
    assert_eq!(rb.field(12), 7);
    for i in 13..24 {
        assert_eq!(rb.field(i), 0, "field {i} should be 0");
    }
}

#[test]
fn field_extracts_provenance_fields() {
    // Set provenance field 0 (grid index 24) to value 63 (0x3F).
    let rb = RowBitmaps::new(0, 0, 0x3F);
    assert_eq!(rb.field(24), 63);
    for i in 25..36 {
        assert_eq!(rb.field(i), 0, "field {i} should be 0");
    }
}

#[test]
fn field_adjacent_packing() {
    // Pack two 6-bit fields into adjective: field0=1, field1=2.
    let adjective = 1i64 | (2i64 << 6);
    let rb = RowBitmaps::new(adjective, 0, 0);
    assert_eq!(rb.field(0), 1);
    assert_eq!(rb.field(1), 2);
}

#[test]
fn field_values_length() {
    let rb = RowBitmaps::ZERO;
    let vals = rb.field_values();
    assert_eq!(vals.len(), 36);
    assert_eq!(vals[0], (0, 0));
    assert_eq!(vals[35], (35, 0));
}

#[test]
fn bit_accessor() {
    // Field 0 = 0b000001 → bit 0 is set, bit 1 is not.
    let rb = RowBitmaps::new(1, 0, 0);
    assert!(rb.bit(0, 0));
    assert!(!rb.bit(0, 1));
}

// --- BitVector216 ---

#[test]
fn bit_vector_from_zero_is_zero_bytes() {
    let bv = RowBitmaps::ZERO.bit_vector();
    assert!(bv.as_bytes().iter().all(|&b| b == 0));
}

#[test]
fn bit_vector_from_row_bitmaps_roundtrips() {
    // Set field 0 = 1 (bit 0 of adjective). Absolute position 0.
    // That sets byte 0 bit 0 of the BitVector216.
    let rb = RowBitmaps::new(1, 0, 0);
    let bv = BitVector216::from_row_bitmaps(&rb);
    assert!(bv.bit_at(0));   // field 0, bit 0 → absolute 0
    assert!(!bv.bit_at(1));
}

#[test]
fn bit_vector_field_bit_coords() {
    // Set field 2 = 0b000010 → bit 1 of field 2 is set.
    // Absolute position = 2 * 6 + 1 = 13.
    let adjective = 0b10i64 << (2 * 6);
    let rb = RowBitmaps::new(adjective, 0, 0);
    let bv = BitVector216::from_row_bitmaps(&rb);
    assert!(bv.bit(2, 1));
    assert!(!bv.bit(2, 0));
    assert!(bv.bit_at(13));
}

#[test]
fn bit_vector_from_presence_bytes_passthrough() {
    // Build a 27-byte pattern with all bits set and verify.
    let all_set = [0xFFu8; 27];
    let bv = BitVector216::from_presence_bytes(&all_set);
    for i in 0..216 {
        assert!(bv.bit_at(i), "bit {i} should be set");
    }
}

#[test]
fn from_presence_bytes_byte_count() {
    // Confirm the canonical 27-byte requirement is enforced.
    let result = std::panic::catch_unwind(|| {
        BitVector216::from_presence_bytes(&[0u8; 26]);
    });
    assert!(result.is_err(), "should panic on wrong byte count");
}

#[test]
fn bit_vector216_byte_count() {
    assert_eq!(BitVector216::BYTE_COUNT, 27);
    assert_eq!(BitVector216::BIT_COUNT, 216);
}

#[test]
fn row_bitmaps_default_is_zero() {
    let rb: RowBitmaps = Default::default();
    assert_eq!(rb, RowBitmaps::ZERO);
}

#[test]
fn field10_sign_extension_fix() {
    // field(10) has local_field=10, shift=60. i64 arithmetic right-shift
    // propagates the sign bit: if bit 63 is set, `i64::MIN >> 60 = -8 =
    // 0xFF...F8`, and `& 0x3F = 0x38 (56)` — WRONG.
    //
    // Correct behavior: cast to u64 first so the shift is logical (zero-
    // filling). For i64::MIN (= 0x8000000000000000):
    //   `(0x8000000000000000u64) >> 60 = 0x8`, `& 0x3F = 8`.
    // Bit 63 is bit 3 of field(10) (since shift=60 and 63-60=3); the
    // correct extraction is 8, not 56.
    let rb = RowBitmaps::new(i64::MIN, i64::MIN, i64::MIN);
    // field(10) = u64-cast-corrected extraction = 8 (NOT 56 as arithmetic shift would give)
    assert_eq!(rb.field(10), 8,
        "field(10) with i64::MIN adjective: u64 logical shift gives 8, not 0x38=56");
    assert_eq!(rb.field(22), 8,
        "field(22) with i64::MIN operational: u64 logical shift gives 8, not 0x38=56");
    assert_eq!(rb.field(34), 8,
        "field(34) with i64::MIN provenance: u64 logical shift gives 8, not 0x38=56");
}
