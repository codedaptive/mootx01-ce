// codechi:test zit
use super::support::{drawer_frame, make_estate_with_store, sample_frame, NOW};
use crate::drawer_store::DrawerStore;
use crate::frames::TunnelCaptureFrame;
use crate::tunnel_operational::TunnelKind;
use uuid::Uuid;

#[test]
fn capture_round_trips() {
    let (estate, store) = make_estate_with_store();
    let captured = estate.capture_tunnel(sample_frame(), NOW).unwrap();
    assert!(!captured.id.is_empty());
    assert_eq!(captured.source_wing, "wing_a");
    assert_eq!(captured.source_room, "room_1");
    assert_eq!(captured.target_wing, "wing_b");
    assert_eq!(captured.target_room, "room_2");
    assert_eq!(captured.label, "links");
    assert_eq!(captured.kind, TunnelKind::References);
    assert_eq!(captured.added_by, "bilby");
    assert_eq!(captured.tombstoned_at, None);
    assert_eq!(captured.removed_by_batch, None);
    let loaded = store.get_tunnel(&captured.id).unwrap().unwrap();
    assert_eq!(loaded, captured);
}

#[test]
fn capture_zero_bitmaps() {
    let (estate, store) = make_estate_with_store();
    let captured = estate.capture_tunnel(sample_frame(), NOW).unwrap();
    assert_eq!(captured.adjective_bitmap, 0);
    assert_eq!(captured.operational_bitmap, 0);
    assert_eq!(captured.provenance_bitmap, 0);
    let loaded = store.get_tunnel(&captured.id).unwrap().unwrap();
    assert_eq!(loaded.adjective_bitmap, 0);
    assert_eq!(loaded.operational_bitmap, 0);
    assert_eq!(loaded.provenance_bitmap, 0);
}

#[test]
fn byte_identical_to_cascade() {
    let (estate, store) = make_estate_with_store();
    let lineage = Uuid::new_v4();
    let first = estate.capture(drawer_frame("v1", lineage), NOW).unwrap();
    let second = estate
        .capture(drawer_frame("v2", lineage), NOW + 100)
        .unwrap();
    let cascade_tunnel = store
        .get_tunnel(&format!("supersedes:{}:{}", second.id, first.id))
        .unwrap()
        .unwrap();
    // wing/room resolved from node tree via parent_node_id.
    let names = store.resolve_node_names(&[second.parent_node_id.clone(), first.parent_node_id.clone()]).unwrap();
    let (second_wing, second_room) = names.get(&second.parent_node_id).expect("second must resolve");
    let (first_wing, first_room) = names.get(&first.parent_node_id).expect("first must resolve");
    let mut frame = TunnelCaptureFrame::new(
        second_wing.clone(),
        second_room.clone(),
        first_wing.clone(),
        first_room.clone(),
        "supersedes",
        "test-agent",
    );
    frame.kind = TunnelKind::Supersedes;
    frame.source_drawer_id = Some(second.id.clone());
    frame.target_drawer_id = Some(first.id.clone());
    let standalone = estate.capture_tunnel(frame, NOW).unwrap();
    assert_eq!(standalone.source_wing, cascade_tunnel.source_wing);
    assert_eq!(standalone.source_room, cascade_tunnel.source_room);
    assert_eq!(standalone.source_drawer_id, cascade_tunnel.source_drawer_id);
    assert_eq!(standalone.target_wing, cascade_tunnel.target_wing);
    assert_eq!(standalone.target_room, cascade_tunnel.target_room);
    assert_eq!(standalone.target_drawer_id, cascade_tunnel.target_drawer_id);
    assert_eq!(standalone.label, cascade_tunnel.label);
    assert_eq!(standalone.kind, cascade_tunnel.kind);
    assert_eq!(standalone.adjective_bitmap, cascade_tunnel.adjective_bitmap);
    assert_eq!(
        standalone.operational_bitmap,
        cascade_tunnel.operational_bitmap
    );
    assert_eq!(
        standalone.provenance_bitmap,
        cascade_tunnel.provenance_bitmap
    );
    assert_eq!(standalone.tombstoned_at, cascade_tunnel.tombstoned_at);
    assert_eq!(standalone.removed_by_batch, cascade_tunnel.removed_by_batch);
}

#[test]
fn endpoints_resolve() {
    let (estate, store) = make_estate_with_store();
    let mut frame = sample_frame();
    frame.source_drawer_id = Some("d-src".to_string());
    frame.target_drawer_id = Some("d-tgt".to_string());
    let captured = estate.capture_tunnel(frame, NOW).unwrap();
    let loaded = store.get_tunnel(&captured.id).unwrap().unwrap();
    assert_eq!(loaded.source_drawer_id.as_deref(), Some("d-src"));
    assert_eq!(loaded.target_drawer_id.as_deref(), Some("d-tgt"));
    assert_eq!(loaded.source_wing, "wing_a");
    assert_eq!(loaded.target_wing, "wing_b");
}

#[test]
fn room_level_endpoints() {
    let (estate, store) = make_estate_with_store();
    let captured = estate.capture_tunnel(sample_frame(), NOW).unwrap();
    let loaded = store.get_tunnel(&captured.id).unwrap().unwrap();
    assert_eq!(loaded.source_drawer_id, None);
    assert_eq!(loaded.target_drawer_id, None);
}

#[test]
fn recallable_from_source() {
    let (estate, store) = make_estate_with_store();
    let captured = estate.capture_tunnel(sample_frame(), NOW).unwrap();
    let from = store.tunnels_from_wing_room("wing_a", "room_1").unwrap();
    assert!(from.iter().any(|t| t.id == captured.id));
}

#[test]
fn recallable_to_target() {
    let (estate, store) = make_estate_with_store();
    let captured = estate.capture_tunnel(sample_frame(), NOW).unwrap();
    let to = store.tunnels_to_wing("wing_b").unwrap();
    assert!(to.iter().any(|t| t.id == captured.id));
}

#[test]
fn kind_default_and_round_trip() {
    let (estate, store) = make_estate_with_store();
    let def = estate.capture_tunnel(sample_frame(), NOW).unwrap();
    assert_eq!(def.kind, TunnelKind::References);
    let mut frame = sample_frame();
    frame.kind = TunnelKind::Blocks;
    let blocks = estate.capture_tunnel(frame, NOW).unwrap();
    let loaded = store.get_tunnel(&blocks.id).unwrap().unwrap();
    assert_eq!(loaded.kind, TunnelKind::Blocks);
}
