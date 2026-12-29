// codechi:test rit
//! Twin of Swift `DreamedTunnelCreateTests`.

use genius_locus_kit::DreamedTunnelOutcome;
use locus_kit::tunnel_operational::{TunnelKind, TunnelLifecycle, TunnelOriginClass};
use uuid::Uuid;

use super::support::{NOW, drawer, gated, open, pair};

#[test]
fn created_tunnel_id_is_uppercase_uuid_string() {
    let (coordinator, handle) = open();
    let a = drawer(&coordinator, &handle, "alpha");
    let b = drawer(&coordinator, &handle, "beta");
    let id = Uuid::parse_str("a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d").expect("uuid");
    let expected = "A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D";

    let report = coordinator
        .write_dreamed_tunnels(&handle, &[gated(&a, &b, id)], 10, "dreaming-daemon", NOW)
        .expect("write");

    assert_eq!(report.outcomes, vec![DreamedTunnelOutcome::Created { tunnel_id: expected.to_string() }]);
    let tunnels = pair(&coordinator, &handle, &a, &b);
    assert_eq!(tunnels.len(), 1);
    assert_eq!(tunnels[0].id, expected);
}

// Gate 1: a gated candidate with no tunnel for the pair writes exactly one
// tunnel, with dreamed provenance and the candidate's id, and one audit event.
#[test]
fn gated_candidate_creates_one_dreamed_tunnel() {
    let (coordinator, handle) = open();
    let a = drawer(&coordinator, &handle, "alpha");
    let b = drawer(&coordinator, &handle, "beta");
    let id = Uuid::new_v4();

    let report = coordinator
        .write_dreamed_tunnels(&handle, &[gated(&a, &b, id)], 10, "dreaming-daemon", NOW)
        .expect("write");

    assert_eq!(report.outcomes, vec![DreamedTunnelOutcome::Created { tunnel_id: id.to_string().to_uppercase() }]);
    let tunnels = pair(&coordinator, &handle, &a, &b);
    assert_eq!(tunnels.len(), 1);
    let tunnel = &tunnels[0];
    assert_eq!(tunnel.id, id.to_string().to_uppercase());
    assert!(tunnel.is_dreamed());
    assert!(!tunnel.is_retired());
    assert_eq!(tunnel.lifecycle(), TunnelLifecycle::Active);
    assert_eq!(tunnel.origin_class(), TunnelOriginClass::Derived);
    assert_eq!(tunnel.added_by, "dreaming-daemon");
    assert_eq!(tunnel.kind, TunnelKind::References);
    assert_eq!(tunnel.label, "co-recall");
    assert_eq!((tunnel.source_drawer_id.as_deref(), tunnel.target_drawer_id.as_deref()), (Some(a.as_str()), Some(b.as_str())));
    assert_eq!((tunnel.source_room.as_str(), tunnel.target_room.as_str()), ("dream-room", "dream-room"));
    let trail = coordinator.estate_for(&handle).expect("estate").audit_trail(&tunnel.id).expect("trail");
    assert_eq!(trail.len(), 1);
    assert_eq!(trail[0].verb, "capture");
    assert_eq!(trail[0].reason, None);
    assert!(trail[0].hlc.physical_time >= NOW);
    assert_eq!(trail[0].after_bitmaps.0, tunnel.adjective_bitmap);
    assert!(trail[0].before_bitmaps.is_none());
    assert_eq!(trail[0].after_bitmaps.2, tunnel.provenance_bitmap);
    assert_eq!(trail[0].after_bitmaps.1, tunnel.operational_bitmap);
    assert_eq!(trail[0].actor, "dreaming-daemon");
}
