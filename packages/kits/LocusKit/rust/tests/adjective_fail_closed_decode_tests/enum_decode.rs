// codechi:test zit
//! Fail-closed decode on the `State`, `Trust` and `AdjectiveSensitivity` enums.

use locus_kit::adjectives::{AdjectiveSensitivity, State, Trust};

/// State raws declared by cookbook §2.3 (bits 0-5). Every other raw, including
/// negatives and anything above 63, is undeclared.
const DECLARED_STATE: [i64; 10] = [0, 1, 2, 3, 16, 17, 18, 19, 32, 33];

/// Trust raws declared by cookbook §2.3 (bits 18-23).
const DECLARED_TRUST: std::ops::RangeInclusive<i64> = 0..=6;

/// Sensitivity raws declared by cookbook §2.3 (bits 6-11). The scale has gaps.
const DECLARED_SENSITIVITY: [i64; 4] = [0, 16, 32, 48];

// --- Full-table parity: every raw in the 6-bit field, every axis. ---

#[test]
fn state_full_table_declared_raws_decode_to_themselves_and_every_other_raw_to_rejected() {
    for raw in 0..=63i64 {
        let expected = if DECLARED_STATE.contains(&raw) { raw } else { State::Rejected.raw_value() };
        assert_eq!(State::from_raw(raw).raw_value(), expected, "state raw {raw}");
    }
}

#[test]
fn trust_full_table_declared_raws_decode_to_themselves_and_every_other_raw_to_ambient() {
    for raw in 0..=63i64 {
        let expected = if DECLARED_TRUST.contains(&raw) { raw } else { Trust::Ambient.raw_value() };
        assert_eq!(Trust::from_raw(raw).raw_value(), expected, "trust raw {raw}");
    }
}

#[test]
fn sensitivity_full_table_declared_raws_decode_to_themselves_and_every_other_raw_to_secret() {
    for raw in 0..=63i64 {
        let expected = if DECLARED_SENSITIVITY.contains(&raw) { raw } else { AdjectiveSensitivity::Secret.raw_value() };
        assert_eq!(AdjectiveSensitivity::from_raw(raw).raw_value(), expected, "sensitivity raw {raw}");
    }
}

// --- Named reserved raws, on the enum. Negatives and 64 are not 6-bit values,
// so they are checked here only. ---

#[test]
fn named_reserved_state_raws_decode_to_rejected() {
    for raw in [4i64, 63, -1, 64] {
        assert_eq!(State::from_raw(raw), State::Rejected, "state raw {raw}");
    }
}

#[test]
fn named_reserved_trust_raws_decode_to_ambient() {
    for raw in [7i64, 63, -1] {
        assert_eq!(Trust::from_raw(raw), Trust::Ambient, "trust raw {raw}");
    }
}

#[test]
fn named_reserved_sensitivity_raws_decode_to_secret() {
    for raw in [1i64, 40, 63, -1] {
        assert_eq!(AdjectiveSensitivity::from_raw(raw), AdjectiveSensitivity::Secret, "sensitivity raw {raw}");
    }
}

// --- Read-up and fail-closed decodes never disagree in the unsafe direction. ---

/// The fail-closed decode is never less sensitive than the read-up decode, for
/// any raw in the 6-bit field. A less sensitive answer would let an undeclared
/// raw pass a gate that reads up.
#[test]
fn sensitivity_fail_closed_decode_is_never_below_the_read_up_decode() {
    for raw in 0..=63i64 {
        let fail_closed = AdjectiveSensitivity::from_raw(raw).raw_value();
        let read_up = AdjectiveSensitivity::from_raw_upward(raw).raw_value();
        assert!(
            fail_closed >= read_up,
            "raw {raw}: from_raw decodes {fail_closed}, below from_raw_upward {read_up}"
        );
    }
}
