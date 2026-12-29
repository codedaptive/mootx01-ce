// codechi:test zit
use std::sync::atomic::Ordering;
use super::manager_lane_client_token_tests_support::{client, paths, port, TokenLane};
use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_outcome::ManagerLaneOutcome;

#[test]
fn failed_held_ping_drops_token_before_next_status() {
    for (mode, error) in [
        (12, ManagerLaneError::BadResponse),
        (9, ManagerLaneError::BadResponse),
        (13, ManagerLaneError::Refused { status: 500, code: Some("failure".into()) }),
        (7, ManagerLaneError::Unavailable),
        (10, ManagerLaneError::Unreachable),
        (14, ManagerLaneError::Busy { retry_after_seconds: Some(1) }),
        (15, ManagerLaneError::Throttled { retry_after_seconds: Some(30) }),
        (11, ManagerLaneError::Refused { status: 401, code: Some("token_required".into()) }),
        (16, ManagerLaneError::BadResponse),
    ] {
        let lane = TokenLane::new();
        let client = client(lane.clone(), port());
        assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
        lane.mode.store(mode, Ordering::SeqCst);
        assert_eq!(client.status(), ManagerLaneOutcome::Failed(error), "mode {mode}");
        let fault = lane.recorded();
        assert_eq!(paths(&fault[3..]), ["/mcp"]);
        assert_eq!(fault[3].authorization.as_deref(), Some("Bearer token-1"));
        lane.mode.store(0, Ordering::SeqCst);
        assert_eq!(client.status(), ManagerLaneOutcome::Connected);
        let records = lane.recorded();
        assert_eq!(paths(&records[4..]), ["/manager/auth/start", "/manager/auth/finish", "/mcp"]);
        assert!(records[4..].iter().all(|r| r.authorization.as_deref() != Some("Bearer token-1")));
        assert_eq!(records.last().unwrap().authorization.as_deref(), Some("Bearer token-2"));
    }
}
