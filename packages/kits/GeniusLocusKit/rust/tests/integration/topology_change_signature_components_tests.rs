use super::node_tree_support::{capture, open, NOW};
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::frames::TunnelCaptureFrame;
use locus_kit::tunnel_operational::TunnelLifecycle;

#[test]
fn drawer_capture_advances_audit_component() {
    let (coordinator, handle) = open();
    capture(&coordinator, &handle, "wing", "room", "alpha", AdjectiveSensitivity::Normal);
    assert_eq!(coordinator.topology_change_signature(&handle).unwrap(), "1,0,0,0,0,0,0,0,0,3,0");
}

#[test]
fn tunnel_only_write_advances_tunnel_component() {
    let (coordinator, handle) = open();
    let a = capture(&coordinator, &handle, "wing", "room", "a", AdjectiveSensitivity::Normal);
    let b = capture(&coordinator, &handle, "wing", "room", "b", AdjectiveSensitivity::Normal);
    assert_eq!(coordinator.topology_change_signature(&handle).unwrap(), "2,0,0,0,0,0,0,0,0,3,0");
    let mut frame = TunnelCaptureFrame::new("wing", "room", "wing", "room", "related", "test");
    frame.source_drawer_id = Some(a.id);
    frame.target_drawer_id = Some(b.id);
    coordinator.capture_tunnel(&handle, frame, NOW).unwrap();
    assert_eq!(coordinator.topology_change_signature(&handle).unwrap(), "2,1,0,0,0,0,0,0,0,3,0");
}

#[test]
fn kg_fact_only_write_advances_kg_fact_component() {
    let (coordinator, handle) = open();
    let drawer = capture(&coordinator, &handle, "wing", "room", "base", AdjectiveSensitivity::Normal);
    assert_eq!(coordinator.topology_change_signature(&handle).unwrap(), "1,0,0,0,0,0,0,0,0,3,0");
    coordinator.add_kg_fact(&handle, "api", "timeout", "30 seconds", &drawer.id, NOW).unwrap();
    assert_eq!(coordinator.topology_change_signature(&handle).unwrap(), "1,0,1,0,0,0,0,0,0,3,0");
}

#[test]
fn retired_tunnel_changes_signature() {
    let (coordinator, handle) = open();
    let a = capture(&coordinator, &handle, "wing", "room", "a", AdjectiveSensitivity::Normal);
    let b = capture(&coordinator, &handle, "wing", "room", "b", AdjectiveSensitivity::Normal);
    let mut frame = TunnelCaptureFrame::new("wing", "room", "wing", "room", "related", "test");
    frame.source_drawer_id = Some(a.id);
    frame.target_drawer_id = Some(b.id);
    let tunnel = coordinator.capture_tunnel(&handle, frame, NOW).unwrap();
    assert_eq!(coordinator.topology_change_signature(&handle).unwrap(), "2,1,0,0,0,0,0,0,0,3,0");
    coordinator.retire_tunnel(&handle, &tunnel.id, "test", NOW).unwrap();
    assert_eq!(coordinator.topology_change_signature(&handle).unwrap(), "2,1,0,1,0,0,0,0,0,3,0");
}

#[test]
fn superseded_tunnel_changes_signature() {
    let (coordinator, handle) = open();
    let mut frame = TunnelCaptureFrame::new("wing", "room", "wing", "room", "related", "test");
    frame.lifecycle = TunnelLifecycle::Superseded;
    coordinator.capture_tunnel(&handle, frame, NOW).unwrap();
    assert_eq!(coordinator.topology_change_signature(&handle).unwrap(), "0,1,0,0,0,0,0,1,0,1,0");
}

#[test]
fn unchanged_estate_signs_equal_twice() {
    let (coordinator, handle) = open();
    let first = coordinator.topology_change_signature(&handle).unwrap();
    let second = coordinator.topology_change_signature(&handle).unwrap();
    assert_eq!(second, first);
}
