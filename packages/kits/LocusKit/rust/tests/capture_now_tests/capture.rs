// codechi:test rit
//! Single captures (drawer, tunnel, chest) stamp with the caller's `now`.

use locus_kit::frames::TunnelCaptureFrame;
use persistence_kit::row_key_derivation::deterministic_row_key;

use super::support::{NOW, assert_audit_at, assert_room_and_wing_at, frame, node, open};

/// 1999-01-01T00:00:00Z, a frame's own event time.
const EVENT_TIME: i64 = 915_148_800_000;
/// 2100-01-01T00:00:00Z, after the wall clock, as in the Swift twin. Only the
/// audit twin runs here: the Rust store is provisioned earlier, so the audit HLC
/// takes the supplied instant as its physical time.
const FUTURE_NOW: i64 = 4_102_444_800_000;

#[test]
fn capture_uses_caller_now() {
    let (estate, store) = open();
    let mut capture = frame("a note on the desk", "Desk");
    capture.subject = Some("A note on the desk".to_owned());
    let drawer = estate.capture(capture, NOW).expect("capture");

    assert_eq!(drawer.filed_at, NOW, "returned filed_at");
    assert_eq!(drawer.event_time, NOW, "event_time falls back to now");
    assert_eq!(drawer.subject_at, Some(NOW), "subject_at");
    let stored = estate.get_drawer(&drawer.id).expect("read").expect("stored drawer");
    assert_eq!(stored.filed_at, NOW, "stored filed_at");
    assert_eq!(stored.event_time, NOW, "stored event_time");
    assert_eq!(stored.subject_at, Some(NOW), "stored subject_at");
    assert_room_and_wing_at(&*store, &stored.parent_node_id, NOW);
    assert_audit_at(&estate, &drawer.id, NOW);
}

#[test]
fn capture_preserves_event_time() {
    let (estate, _store) = open();
    let mut capture = frame("an old letter", "Desk");
    capture.event_time = Some(EVENT_TIME);
    let drawer = estate.capture(capture, NOW).expect("capture");

    assert_eq!(drawer.event_time, EVENT_TIME, "the frame's own event time is kept");
    assert_eq!(drawer.filed_at, NOW, "filed_at is the supplied now");
    let stored = estate.get_drawer(&drawer.id).expect("read").expect("stored drawer");
    assert_eq!(stored.event_time, EVENT_TIME, "stored event time");
    assert_eq!(stored.filed_at, NOW, "stored filed_at");
}

#[test]
fn capture_audit_uses_caller_now() {
    let (estate, _store) = open();
    let drawer = estate.capture(frame("audited note", "Desk"), FUTURE_NOW).expect("capture");
    assert_eq!(drawer.filed_at, FUTURE_NOW, "filed_at is the supplied now");
    let stamps: Vec<i64> = estate
        .audit_trail(&drawer.id)
        .expect("audit trail")
        .iter()
        .filter(|event| event.verb == "capture")
        .map(|event| event.hlc.physical_time)
        .collect();
    assert_eq!(stamps, vec![FUTURE_NOW], "one capture audit event, physically stamped at the caller's now");
}

#[test]
fn capture_tunnel_uses_caller_now() {
    let (estate, store) = open();
    let tunnel = estate
        .capture_tunnel(TunnelCaptureFrame::new("Study", "Desk", "Study", "Shelf", "links to", "bilby"), NOW)
        .expect("tunnel");

    assert_eq!(tunnel.filed_at, NOW, "returned filed_at");
    let stored = estate.get_tunnel(&tunnel.id).expect("read").expect("stored tunnel");
    assert_eq!(stored.filed_at, NOW, "stored filed_at");
    let audit = store
        .storage()
        .expect("storage must be available")
        .audit_log()
        .events_for_row(deterministic_row_key(&tunnel.id))
        .expect("audit read");
    assert!(audit.is_empty(), "a tunnel capture writes no genesis audit event: {audit:?}");
}

#[test]
fn capture_in_chest_uses_caller_now() {
    let (estate, store) = open();
    estate.capture(frame("first note", "Desk"), NOW).expect("first capture");
    let chests = estate.rebin_room("Study", "Desk", NOW).expect("rebin");
    assert!(chests >= 1, "the re-bin deals the room's drawer into a chest");

    let placed = estate.capture(frame("second note", "Desk"), NOW).expect("capture into chest");
    let chest = node(&*store, &placed.parent_node_id);
    assert_eq!(chest.depth, 3, "the drawer is placed in a chest, not on the room");
    assert_eq!(chest.created_at, NOW, "the chest carries the supplied now");
    assert_eq!(placed.filed_at, NOW, "filed_at");
    assert_eq!(placed.event_time, NOW, "event_time falls back to now");
    assert_audit_at(&estate, &placed.id, NOW);
}
