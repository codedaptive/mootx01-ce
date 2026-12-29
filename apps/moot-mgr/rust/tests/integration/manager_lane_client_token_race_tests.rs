use std::sync::atomic::Ordering;
use moot_mgr::manager_lane::{ManagerLaneError, ManagerLaneOutcome};
use super::manager_lane_client_token_tests_support::{client, paths, port, TokenLane};

#[test]
fn stale_invalid_ping_does_not_clear_new_token() {
    let (lane, events, release) = TokenLane::new();
    let client = client(lane.clone(), port());
    assert_eq!(client.connect("old-password"), ManagerLaneOutcome::Connected);
    lane.hold.store(1, Ordering::SeqCst);
    let other = client.clone(); let stale = std::thread::spawn(move || other.status());
    events.recv().unwrap();
    lane.salt.store(8, Ordering::SeqCst);
    assert_eq!(client.connect("new-password"), ManagerLaneOutcome::Connected);
    release.send(()).unwrap();
    assert_eq!(stale.join().unwrap(), ManagerLaneOutcome::Failed(ManagerLaneError::CredentialStale));
    assert_eq!(lane.recorded().len(), 8);
    assert_eq!(client.status(), ManagerLaneOutcome::Connected);
    let records = lane.recorded();
    assert_eq!(paths(&records[8..]), ["/mcp"]);
    assert_eq!(records[8].authorization.as_deref(), Some("Bearer token-2"));
}
