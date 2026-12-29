// codechi:test zit
use super::*;
use crate::tunnel_operational::TunnelKind;

fn sample() -> Tunnel {
    Tunnel::new(
        "t-1".to_string(),
        "wing_owner".to_string(),
        "kitchen".to_string(),
        "wing_owner".to_string(),
        "pantry".to_string(),
        "shelves-into".to_string(),
        "alice".to_string(),
        1_700_000_000,
    )
}

#[test]
fn defaults_match_swift_initializer() {
    let t = sample();
    assert_eq!(t.kind, TunnelKind::References);
    assert_eq!(t.adjective_bitmap, 0);
    assert_eq!(t.operational_bitmap, 0);
    assert_eq!(t.provenance_bitmap, 0);
    assert_eq!(t.source_drawer_id, None);
    assert_eq!(t.target_drawer_id, None);
    assert_eq!(t.tombstoned_at, None);
    assert_eq!(t.removed_by_batch, None);
    assert_eq!(t.order_key, None);
    assert_eq!(t.ext, None);
}

#[test]
fn fields_round_trip() {
    let mut t = sample();
    t.adjective_bitmap = 42;
    t.operational_bitmap = 17;
    t.provenance_bitmap = 99;
    t.source_drawer_id = Some("d-1".to_string());
    t.target_drawer_id = Some("d-2".to_string());
    t.tombstoned_at = Some(1_700_001_000);
    t.removed_by_batch = Some("batch-1".to_string());

    let cloned = t.clone();
    assert_eq!(cloned, t);
}
