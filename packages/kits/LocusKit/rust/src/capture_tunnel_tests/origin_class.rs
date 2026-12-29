// codechi:test zit
use super::support::{make_estate_with_store, sample_frame, NOW};
use crate::drawer_store::DrawerStore;
use crate::tunnel_operational::TunnelOriginClass;

/// Default `origin_class` is `UserExplicit` and the captured tunnel's
/// `operational_bitmap` is zero.
#[test]
fn origin_class_default_is_user_explicit_and_zero_bitmap() {
    let (estate, store) = make_estate_with_store();
    let frame = sample_frame(); // origin_class defaults to UserExplicit
    let captured = estate.capture_tunnel(frame, NOW).unwrap();
    assert_eq!(captured.origin_class(), TunnelOriginClass::UserExplicit);
    assert_eq!(captured.operational_bitmap, 0);
    let loaded = store.get_tunnel(&captured.id).unwrap().unwrap();
    assert_eq!(loaded.origin_class(), TunnelOriginClass::UserExplicit);
    assert_eq!(loaded.operational_bitmap, 0);
}

/// Round-trip all five `TunnelOriginClass` variants through capture and
/// verify both the decoded enum and the raw bit pattern.
#[test]
fn origin_class_round_trips_all_five_raws() {
    let (estate, store) = make_estate_with_store();
    // (origin_class, expected bits 6–8 in operational_bitmap)
    let cases: &[(TunnelOriginClass, i64)] = &[
        (TunnelOriginClass::UserExplicit, 0 << 6),  // raw 0
        (TunnelOriginClass::Derived, 1 << 6),       // raw 1
        (TunnelOriginClass::Imported, 2 << 6),      // raw 2
        (TunnelOriginClass::FederatedSync, 3 << 6), // raw 3
        (TunnelOriginClass::Migration, 4 << 6),     // raw 4
    ];
    for &(origin_class, expected_bits) in cases {
        let mut frame = sample_frame();
        frame.origin_class = origin_class;
        let captured = estate.capture_tunnel(frame, NOW).unwrap();
        let loaded = store.get_tunnel(&captured.id).unwrap().unwrap();
        assert_eq!(loaded.origin_class(), origin_class);
        assert_eq!(loaded.operational_bitmap, expected_bits);
    }
}

/// `.Imported` (raw 2) encodes to `2 << 6 = 0x80 = 128`, the VaultKit import case.
#[test]
fn imported_origin_class_encodes_to_0x80() {
    let (estate, store) = make_estate_with_store();
    let mut frame = sample_frame();
    frame.origin_class = TunnelOriginClass::Imported;
    let captured = estate.capture_tunnel(frame, NOW).unwrap();
    let loaded = store.get_tunnel(&captured.id).unwrap().unwrap();
    // imported (raw 2) at shift 6, width 3 → 2 << 6 = 0x80.
    assert_eq!(loaded.operational_bitmap, 0x80);
    assert_eq!(loaded.origin_class().raw_value(), 2);
    assert_eq!(loaded.origin_class(), TunnelOriginClass::Imported);
}

/// `.Imported` encodes to `operational_bitmap == 0x80`, the value both ports assert.
#[test]
fn imported_origin_class_swift_rust_parity() {
    let (estate, _store) = make_estate_with_store();
    let mut frame = sample_frame();
    frame.origin_class = TunnelOriginClass::Imported;
    let captured = estate.capture_tunnel(frame, NOW).unwrap();
    assert_eq!(captured.operational_bitmap, 0x80);
}
