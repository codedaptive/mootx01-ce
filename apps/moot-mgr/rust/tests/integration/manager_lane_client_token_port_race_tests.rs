use std::sync::atomic::Ordering;
use moot_mgr::manager_lane::{ManagerLaneError, ManagerLaneOutcome};
use super::manager_lane_client_token_tests_support::{client, paths, port, TokenLane};

#[test]
fn connect_finishing_on_a_after_b_was_seen_does_not_hold_its_token() {
    let (lane, events, release) = TokenLane::new(); let port = port(); let client = client(lane.clone(), port.clone());
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    lane.hold.store(2, Ordering::SeqCst);
    let other = client.clone(); let connecting = std::thread::spawn(move || other.connect("password"));
    events.recv().unwrap();
    lane.block_port.store(23456, Ordering::SeqCst); *port.lock().unwrap() = Some(23456);
    assert_eq!(client.status(), ManagerLaneOutcome::Failed(ManagerLaneError::Unreachable));
    *port.lock().unwrap() = Some(12345);
    assert_eq!(client.status(), ManagerLaneOutcome::Connected);
    release.send(()).unwrap();
    assert_eq!(connecting.join().unwrap(), ManagerLaneOutcome::Connected);
    assert_eq!(client.status(), ManagerLaneOutcome::Connected);
    let records = lane.recorded();
    assert_eq!(paths(&records[6..]), ["/manager/auth/start", "/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp"]);
    assert_eq!(records[6..].iter().map(|r| r.port).collect::<Vec<_>>(), [23456, 12345, 12345, 12345, 12345]);
    assert_eq!(records.last().unwrap().authorization.as_deref(), Some("Bearer token-3"));
    assert!(records[6..].iter().all(|r| !matches!(r.authorization.as_deref(), Some("Bearer token-1" | "Bearer token-2"))));
}
#[test]
fn status_finish_on_a_after_b_was_seen_does_not_use_its_token() {
    let (lane, events, release) = TokenLane::new(); let port = port(); let client = client(lane.clone(), port.clone());
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    lane.expire.store(true, Ordering::SeqCst); lane.hold.store(3, Ordering::SeqCst);
    let other = client.clone(); let checking = std::thread::spawn(move || other.status());
    events.recv().unwrap();
    lane.block_port.store(23456, Ordering::SeqCst); *port.lock().unwrap() = Some(23456);
    assert_eq!(client.status(), ManagerLaneOutcome::Failed(ManagerLaneError::Unreachable));
    *port.lock().unwrap() = Some(12345);
    assert_eq!(client.status(), ManagerLaneOutcome::Connected);
    let before = lane.recorded().len();
    release.send(()).unwrap();
    assert_eq!(checking.join().unwrap(), ManagerLaneOutcome::Failed(ManagerLaneError::Unreachable));
    assert_eq!(lane.recorded().len(), before);
    assert_eq!(client.status(), ManagerLaneOutcome::Connected);
    let records = lane.recorded();
    assert_eq!(paths(&records[before..]), ["/mcp"]);
    assert_eq!(records[before].port, 12345);
    assert_eq!(records[before].authorization.as_deref(), Some("Bearer token-2"));
}
#[test]
fn stale_status_on_a_epoch_does_not_drop_same_keys_stored_on_b() {
    let (lane, events, release) = TokenLane::new(); let port = port(); let client = client(lane.clone(), port.clone());
    assert_eq!(client.connect("same-password"), ManagerLaneOutcome::Connected);
    lane.expire.store(true, Ordering::SeqCst); lane.hold.store(4, Ordering::SeqCst);
    let other = client.clone(); let checking = std::thread::spawn(move || other.status());
    events.recv().unwrap(); *port.lock().unwrap() = Some(23456);
    assert_eq!(client.connect("same-password"), ManagerLaneOutcome::Connected);
    release.send(()).unwrap();
    assert_eq!(checking.join().unwrap(), ManagerLaneOutcome::Failed(ManagerLaneError::CredentialStale));
    assert_eq!(client.status(), ManagerLaneOutcome::Connected);
    let records = lane.recorded();
    assert_eq!(paths(&records[5..]), ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp"]);
    assert!(records[5..].iter().all(|r| r.port == 23456 && r.authorization.as_deref() != Some("Bearer token-1")));
    assert_eq!(records.last().unwrap().authorization.as_deref(), Some("Bearer token-2"));
}
