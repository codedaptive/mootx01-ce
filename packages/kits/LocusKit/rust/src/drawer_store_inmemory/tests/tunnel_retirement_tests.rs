// codechi:test zit
//! Tunnel retirement (bit 13): `retire_tunnel`, `unretire_tunnel` and the operational bits they leave alone.
use super::*;

// -----------------------------------------------------------------
// Tunnel retirement tests
// -----------------------------------------------------------------

#[test]
fn retire_tunnel_sets_bit_13_and_persists() {
    let store = open_store();
    let t = dreamed_tunnel("td-1");
    store.add_tunnel(&t).unwrap();

    store.retire_tunnel("td-1", "bilby", NOW).unwrap();

    let fetched = store.get_tunnel("td-1").unwrap().expect("tunnel must exist");
    assert!(fetched.is_retired(), "bit 13 must be set after retire_tunnel");
    assert_eq!(fetched.operational_bitmap & Tunnel::IS_RETIRED_BIT, Tunnel::IS_RETIRED_BIT);
}

#[test]
fn unretire_tunnel_clears_bit_13() {
    let store = open_store();
    store.add_tunnel(&dreamed_tunnel("td-2")).unwrap();
    store.retire_tunnel("td-2", "bilby", NOW).unwrap();

    store.unretire_tunnel("td-2", "bilby", NOW).unwrap();

    let fetched = store.get_tunnel("td-2").unwrap().expect("tunnel must exist");
    assert!(!fetched.is_retired(), "bit 13 must be cleared after unretire_tunnel");
}

#[test]
fn retire_tunnel_returns_not_found_for_unknown_id() {
    let store = open_store();
    let result = store.retire_tunnel("no-such-tunnel", "bilby", NOW);
    assert!(
        matches!(result, Err(LocusKitError::TunnelNotFound { .. })),
        "must return TunnelNotFound for unknown tunnel id"
    );
}

#[test]
fn unretire_tunnel_returns_not_found_for_unknown_id() {
    let store = open_store();
    let result = store.unretire_tunnel("no-such-tunnel", "bilby", NOW);
    assert!(
        matches!(result, Err(LocusKitError::TunnelNotFound { .. })),
        "must return TunnelNotFound for unknown tunnel id"
    );
}

#[test]
fn retire_unretire_round_trip_preserves_other_bits() {
    let store = open_store();
    // Set direction=bidirectional (raw 1 in bits 0-2) and lifecycle=proposed (raw 1 in bits 3-5).
    let mut t = declared_tunnel("td-bits");
    t.operational_bitmap = 1 | (1 << 3); // direction=bidirectional, lifecycle=proposed
    store.add_tunnel(&t).unwrap();

    store.retire_tunnel("td-bits", "bilby", NOW).unwrap();
    store.unretire_tunnel("td-bits", "bilby", NOW).unwrap();

    let restored = store.get_tunnel("td-bits").unwrap().expect("must exist");
    assert_eq!(
        restored.operational_bitmap,
        t.operational_bitmap,
        "round-trip must leave operational_bitmap identical"
    );
}

#[test]
fn retirement_does_not_disturb_other_operational_bits() {
    let store = open_store();
    let mut t = dreamed_tunnel("td-bits2");
    // direction=bidirectional (1), lifecycle=proposed (1 << 3)
    t.operational_bitmap = 1 | (1 << 3);
    store.add_tunnel(&t).unwrap();

    store.retire_tunnel("td-bits2", "bilby", NOW).unwrap();

    let fetched = store.get_tunnel("td-bits2").unwrap().expect("must exist");
    assert!(fetched.is_retired());
    assert_eq!(
        fetched.direction(),
        crate::tunnel_operational::TunnelDirection::Bidirectional,
        "direction bits must survive retirement"
    );
    assert_eq!(
        fetched.lifecycle(),
        crate::tunnel_operational::TunnelLifecycle::Proposed,
        "lifecycle bits must survive retirement"
    );
}
