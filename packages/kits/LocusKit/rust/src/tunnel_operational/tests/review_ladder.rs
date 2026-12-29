// codechi:test zit
use super::support::t_with;
use crate::tunnel::Tunnel;
use crate::tunnel_operational::{TunnelDirection, TunnelLifecycle};

// ─── Review-ladder accessor tests (bits 14/15) ──

#[test]
fn is_endorsed_defaults_false_and_bit_is_fourteen() {
    assert!(!t_with(0).is_endorsed(), "fresh tunnel is not endorsed");
    assert_eq!(Tunnel::IS_ENDORSED_BIT, 1 << 14);
    let endorsed = t_with(0).with_endorsed();
    assert!(endorsed.is_endorsed());
    assert_eq!(endorsed.operational_bitmap & (1 << 14), 1 << 14);
}

#[test]
fn is_contested_defaults_false_and_bit_is_fifteen() {
    assert!(!t_with(0).is_contested(), "fresh tunnel is not contested");
    assert_eq!(Tunnel::IS_CONTESTED_BIT, 1 << 15);
    let contested = t_with(0).with_contested();
    assert!(contested.is_contested());
    assert_eq!(contested.operational_bitmap & (1 << 15), 1 << 15);
}

#[test]
fn endorsed_and_contested_do_not_disturb_other_bits() {
    // direction=bidirectional, lifecycle=proposed, retired set.
    let bits: i64 = 1 | (1 << 3) | (1 << 13);
    let t = t_with(bits).with_endorsed().with_contested();
    assert_eq!(t.direction(), TunnelDirection::Bidirectional);
    assert_eq!(t.lifecycle(), TunnelLifecycle::Proposed);
    assert!(t.is_retired());
    assert!(t.is_endorsed());
    assert!(t.is_contested());
    // Clearing either bit restores exactly the prior bitmap and
    // does not disturb its sibling (quad "clear" leg).
    let mut cleared = t.clone();
    cleared.operational_bitmap &= !Tunnel::IS_ENDORSED_BIT;
    assert!(!cleared.is_endorsed());
    assert!(cleared.is_contested());
    assert_eq!(cleared.operational_bitmap & bits, bits);
}

#[test]
fn with_endorsed_does_not_touch_lifecycle() {
    // Endorsed is NOT a lifecycle case — a proposed tunnel stays
    // proposed through endorsement (only the user activates).
    let proposed = t_with(1 << 3);
    assert_eq!(proposed.with_endorsed().lifecycle(), TunnelLifecycle::Proposed);
}
