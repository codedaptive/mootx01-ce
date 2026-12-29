// codechi:test zit
use super::*;

#[test]
fn round_trip_preserves_value() {
    for v in [0_i64, 1, -1, i64::MAX, i64::MIN, 0x1234_5678_9abc_def0_i64] {
        assert_eq!(column_from_fingerprint(&fingerprint_from_column(v)), v);
    }
}

#[test]
fn fingerprint_blocks_1_to_3_are_zero() {
    let fp = fingerprint_from_column(0x1234_i64);
    assert_eq!(fp.block1, 0);
    assert_eq!(fp.block2, 0);
    assert_eq!(fp.block3, 0);
}
