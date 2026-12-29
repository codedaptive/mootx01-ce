// codechi:test zit
//! Capture and proposal stamps come from the caller's `now`.
use super::support::*;

// ── Capture stamps come from the caller's `now` ──

/// An authored-in-the-world instant (2022-07-01T00:00:00Z).
const AUTHORED_AT: i64 = 1_656_633_600_000;

#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn row_only_capture_stamps_caller_instant() {
    let (coord, h) = open_one();
    let mut frame = cap_frame("caller instant row capture");
    frame.event_time = Some(AUTHORED_AT);
    let drawer = coord.capture(&h, frame, CALLER_NOW).expect("capture");
    assert_eq!(drawer.filed_at, CALLER_NOW, "returned filed_at must be the caller's now");
    assert_eq!(drawer.event_time, AUTHORED_AT, "returned event_time must keep the frame's value");
    let stored = coord.estate_for(&h).unwrap().get_drawer(&drawer.id).unwrap().expect("persisted");
    assert_eq!(stored.filed_at, CALLER_NOW, "persisted filed_at must be the caller's now");
    assert_eq!(stored.event_time, AUTHORED_AT, "persisted event_time must keep the frame's value");
}

#[test]
fn tunnel_capture_stamps_caller_instant() {
    let (coord, h) = open_one();
    let tunnel = coord
        .capture_tunnel(&h, tunnel_frame("study", "kitchen", "links"), CALLER_NOW)
        .expect("capture_tunnel");
    assert_eq!(tunnel.filed_at, CALLER_NOW, "returned filed_at must be the caller's now");
    let stored = coord.estate_for(&h).unwrap().get_tunnel(&tunnel.id).unwrap().expect("persisted");
    assert_eq!(stored.filed_at, CALLER_NOW, "persisted filed_at must be the caller's now");
}

#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn hunter_tunnel_stamps_caller_instant() {
    let (coord, h, vs) = open_one_with_vectors();
    let near = hunt_near();
    hunt_plant(&coord, &h, &vs, "the api timeout is 30 seconds", &near);
    hunt_plant(&coord, &h, &vs, "the api timeout is 90 seconds", &near);
    let report = coord
        .hunt_contradictions(&h, "minilm-v6", 50, None, 64, CALLER_NOW)
        .expect("hunt");
    assert_eq!(report.proposed.len(), 1);
    let tunnel = coord
        .estate_for(&h)
        .unwrap()
        .get_tunnel(&report.proposed[0].tunnel_id)
        .unwrap()
        .expect("persisted");
    assert_eq!(tunnel.filed_at, CALLER_NOW, "hunter tunnel must file at the caller's now");
}

#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn sweep_proposal_stamps_caller_instant() {
    let (coord, h, vs) = open_one_with_vectors();
    let near = hunt_near();
    hunt_plant(&coord, &h, &vs, "the api timeout is 30 seconds", &near);
    hunt_plant(&coord, &h, &vs, "the api timeout is 90 seconds", &near);
    let report = coord
        .propose_conflict_tunnels(&h, "minilm-v6", 50, 10, CALLER_NOW)
        .expect("propose");
    assert_eq!(report.proposed_tier3_ids.len(), 1);
    let tunnel = coord
        .estate_for(&h)
        .unwrap()
        .get_tunnel(&report.proposed_tier3_ids[0])
        .unwrap()
        .expect("persisted");
    assert_eq!(tunnel.filed_at, CALLER_NOW, "sweep proposal must file at the caller's now");
}
