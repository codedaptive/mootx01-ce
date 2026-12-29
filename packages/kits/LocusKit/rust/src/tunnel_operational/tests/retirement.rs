// codechi:test zit
use super::support::t_with;
use crate::tunnel::Tunnel;
use crate::tunnel_operational::{TunnelDirection, TunnelLifecycle};

// ─── Retirement accessor tests ──────────

#[test]
fn is_retired_is_bit_thirteen() {
    let t = t_with(0);
    assert!(!t.is_retired(), "fresh tunnel should not be retired");
    let retired = t.with_retired();
    assert!(retired.is_retired(), "with_retired should set bit 13");
    // verify bit 13 specifically: 1 << 13 = 8192
    assert_eq!(retired.operational_bitmap & (1 << 13), 1 << 13);
}

#[test]
fn with_retired_does_not_disturb_other_operational_bits() {
    // Set bits 0, 3, 12 (direction=bidirectional, lifecycle=proposed, has_inverse)
    let bits: i64 = 1 | (1 << 3) | (1 << 12);
    let t = t_with(bits);
    let retired = t.with_retired();
    assert!(retired.is_retired());
    // other bits must be preserved
    assert_eq!(retired.direction(), TunnelDirection::Bidirectional);
    assert_eq!(retired.lifecycle(), TunnelLifecycle::Proposed);
    assert!(retired.has_inverse());
}

#[test]
fn with_unretired_clears_retirement_flag() {
    let t = t_with(1 << 13); // start retired
    assert!(t.is_retired());
    let active = t.with_unretired();
    assert!(!active.is_retired(), "with_unretired should clear bit 13");
}

#[test]
fn retire_then_unretire_round_trips() {
    let original = t_with(0b101); // some bits set
    let retired = original.with_retired();
    let restored = retired.with_unretired();
    assert_eq!(
        original.operational_bitmap,
        restored.operational_bitmap,
        "bitmap must be identical after retire→unretire"
    );
}

#[test]
fn is_retired_bit_matches_swift_constant() {
    // Bit 13: 1 << 13 = 8192.
    assert_eq!(Tunnel::IS_RETIRED_BIT, 8192);
}
