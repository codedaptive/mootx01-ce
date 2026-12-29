// codechi:test zit
use super::*;

#[test]
fn and_mask_matches_field_equality() {
    // bits 0–3 = 5, mask 0xF expects exactly 5.
    assert!(and_mask(0x5, 0xF, 0x5));
    assert!(!and_mask(0x6, 0xF, 0x5));
    // High bits do not leak in.
    assert!(and_mask(0x5 | (1 << 30), 0xF, 0x5));
}

#[test]
fn and_mask_aligned_expected_at_field_position() {
    // bits 4–7 = 3 → bitmap 0x30, mask 0xF0, expected 0x30 (NOT 3).
    assert!(and_mask(0x30, 0xF0, 0x30));
    assert!(!and_mask(0x30, 0xF0, 0x20));
}

#[test]
fn threshold_less_than() {
    // bits 0–3 carries 2, expect `< 3`.
    assert!(threshold_compare(0x2, 0xF, 0, ThresholdOp::LessThan, 3));
    assert!(!threshold_compare(0x3, 0xF, 0, ThresholdOp::LessThan, 3));
}

#[test]
fn threshold_less_than_or_equal() {
    assert!(threshold_compare(
        0x3,
        0xF,
        0,
        ThresholdOp::LessThanOrEqual,
        3
    ));
    assert!(!threshold_compare(
        0x4,
        0xF,
        0,
        ThresholdOp::LessThanOrEqual,
        3
    ));
}

#[test]
fn threshold_greater_than_or_equal() {
    // bits 12–15 carries 4, expect `>= 4`.
    assert!(threshold_compare(
        4_i64 << 12,
        0xF000,
        12,
        ThresholdOp::GreaterThanOrEqual,
        4
    ));
    assert!(!threshold_compare(
        3_i64 << 12,
        0xF000,
        12,
        ThresholdOp::GreaterThanOrEqual,
        4
    ));
}

#[test]
fn shift_extract_isolates_field() {
    // bits 4–7 = 3 → bitmap 0x30, shift 4, mask 0xF → 3.
    assert_eq!(shift_extract(0x30, 4, 0xF), 3);
    // Trailing high bits do not leak in.
    assert_eq!(shift_extract(0x30 | (1 << 30), 4, 0xF), 3);
}
