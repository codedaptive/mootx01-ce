use std::sync::atomic::Ordering;
use moot_mgr::manager_lane::{ManagerLaneError, ManagerLaneOutcome};
use super::manager_lane_client_token_tests_support::{client, paths, port, TokenLane};

#[test]
fn stale_status_does_not_drop_new_credential() {
    let (lane, events, release) = TokenLane::new();
    let client = client(lane.clone(), port());
    assert_eq!(client.connect("old-password"), ManagerLaneOutcome::Connected);
    lane.expire.store(true, Ordering::SeqCst);
    lane.hold.store(4, Ordering::SeqCst);
    let other = client.clone(); let old_status = std::thread::spawn(move || other.status());
    events.recv().unwrap();
    lane.salt.store(8, Ordering::SeqCst);
    assert_eq!(client.connect("new-password"), ManagerLaneOutcome::Connected);
    release.send(()).unwrap();
    assert_eq!(old_status.join().unwrap(), ManagerLaneOutcome::Failed(ManagerLaneError::CredentialStale));
    assert_eq!(lane.recorded().len(), 8);
    assert_eq!(client.status(), ManagerLaneOutcome::Connected);
    let records = lane.recorded();
    assert_eq!(paths(&records[8..]), ["/mcp"]);
    assert_eq!(records[8].authorization.as_deref(), Some("Bearer token-2"));
}
