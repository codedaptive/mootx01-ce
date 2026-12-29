use std::sync::atomic::Ordering;
use moot_mgr::manager_lane::{ManagerLaneError, ManagerLaneOutcome};
use super::manager_lane_client_token_tests_support::{client, paths, port, TokenLane};

#[test]
fn delayed_fresh_ping_failure_does_not_drop_newer_token() {
    let (lane, events, release) = TokenLane::new();
    let port = port();
    let client = client(lane.clone(), port.clone());
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    *port.lock().unwrap() = Some(23456);
    lane.mode.store(7, Ordering::SeqCst);
    lane.hold.store(2, Ordering::SeqCst);
    let other = client.clone();
    let old_status = std::thread::spawn(move || other.status());
    events.recv().unwrap();
    lane.mode.store(0, Ordering::SeqCst);
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    release.send(()).unwrap();
    assert_eq!(old_status.join().unwrap(), ManagerLaneOutcome::Failed(ManagerLaneError::Unavailable));
    let before = lane.recorded().len();
    assert_eq!(client.status(), ManagerLaneOutcome::Connected);
    let records = lane.recorded();
    assert_eq!(paths(&records[before..]), ["/mcp"]);
    assert_eq!(records.last().unwrap().authorization.as_deref(), Some("Bearer token-3"));
}
