use std::sync::atomic::Ordering;
use moot_mgr::manager_lane::{ManagerLaneError, ManagerLaneOutcome};
use super::manager_lane_client_token_tests_support::{client, paths, port, TokenLane};

#[test]
fn status_finish_does_not_replace_token_for_new_credential() {
    let (lane, events, release) = TokenLane::new();
    let client = client(lane.clone(), port());
    assert_eq!(client.connect("old-password"), ManagerLaneOutcome::Connected);
    lane.expire.store(true, Ordering::SeqCst);
    lane.hold.store(3, Ordering::SeqCst);
    let old_client = client.clone();
    let old_status = std::thread::spawn(move || old_client.status());
    events.recv().unwrap();

    lane.salt.store(8, Ordering::SeqCst);
    assert_eq!(client.connect("new-password"), ManagerLaneOutcome::Connected);
    release.send(()).unwrap();
    assert_eq!(old_status.join().unwrap(), ManagerLaneOutcome::Connected);

    let before = lane.recorded().len();
    assert_eq!(client.status(), ManagerLaneOutcome::Connected);
    let requests = lane.recorded();
    assert_eq!(paths(&requests[before..]), ["/mcp"]);
    assert_eq!(requests.last().unwrap().authorization.as_deref(), Some("Bearer token-2"));
}

#[test]
fn failed_fresh_ping_does_not_clear_equal_token_from_new_epoch() {
    let (lane, events, release) = TokenLane::new();
    lane.repeat_token.store(true, Ordering::SeqCst);
    let port = port();
    let client = client(lane.clone(), port.clone());
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    *port.lock().unwrap() = None;
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Failed(ManagerLaneError::LaneNotRunning));
    *port.lock().unwrap() = Some(12345);
    lane.mode.store(7, Ordering::SeqCst);
    lane.hold.store(2, Ordering::SeqCst);
    let old_client = client.clone();
    let old_status = std::thread::spawn(move || old_client.status());
    events.recv().unwrap();

    *port.lock().unwrap() = None;
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Failed(ManagerLaneError::LaneNotRunning));
    *port.lock().unwrap() = Some(12345);
    lane.mode.store(0, Ordering::SeqCst);
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    release.send(()).unwrap();
    assert_eq!(old_status.join().unwrap(), ManagerLaneOutcome::Failed(ManagerLaneError::Unavailable));

    let before = lane.recorded().len();
    assert_eq!(client.status(), ManagerLaneOutcome::Connected);
    let requests = lane.recorded();
    assert_eq!(paths(&requests[before..]), ["/mcp"]);
    assert_eq!(requests.last().unwrap().authorization.as_deref(), Some("Bearer token-1"));
}
