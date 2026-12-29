// codechi:test rit
use super::declared_state;
use super::test_support::DECLARED;
use substrate_types::RowState;

#[test]
fn declared_state_is_none_exactly_for_undeclared_state_raws() {
    for raw in 0..64i64 {
        let declared = DECLARED.contains(&raw);
        // The hard-coded set must agree with the enum it mirrors.
        assert_eq!(RowState::from_raw(raw as u8).is_some(), declared, "RowState::from_raw({raw})");
        let expected = if declared { RowState::from_raw(raw as u8) } else { None };
        assert_eq!(declared_state(raw), expected, "declared_state({raw})");
    }
}

#[test]
fn declared_state_ignores_bits_above_the_state_field() {
    // Bit 40 is an access or flag bit, outside the state field (bits 0-5), so
    // setting it must not change the result for any raw.
    for raw in 0..64i64 {
        let with_high_bit = raw | (1 << 40);
        assert_eq!(declared_state(with_high_bit), declared_state(raw), "declared_state({raw} | 1 << 40)");
    }
}
