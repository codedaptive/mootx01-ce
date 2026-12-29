// codechi:test zit
use std::sync::atomic::Ordering;
use super::manager_lane_client_token_tests_support::{client, paths, port, TokenLane};
use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_outcome::ManagerLaneOutcome;

#[test]
fn failed_fresh_ping_drops_token_before_next_status() {
    for (mode, error) in [
        (12, ManagerLaneError::BadResponse),
        (9, ManagerLaneError::BadResponse),
        (13, ManagerLaneError::Refused { status: 500, code: Some("failure".into()) }),
        (15, ManagerLaneError::Throttled { retry_after_seconds: Some(30) }),
        (10, ManagerLaneError::Unreachable),
    ] {
        let lane = TokenLane::new();
        let client = client(lane.clone(), port());
        assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
        lane.expire.store(true, Ordering::SeqCst);
        lane.mode.store(mode, Ordering::SeqCst);
        assert_eq!(client.status(), ManagerLaneOutcome::Failed(error), "mode {mode}");
        let failed = lane.recorded();
        assert_eq!(paths(&failed[3..]), ["/mcp", "/manager/auth/start", "/manager/auth/finish", "/mcp"]);
        assert_eq!(failed.last().unwrap().authorization.as_deref(), Some("Bearer token-2"));
        lane.mode.store(0, Ordering::SeqCst);
        assert_eq!(client.status(), ManagerLaneOutcome::Connected);
        let records = lane.recorded();
        assert_eq!(paths(&records[7..]), ["/manager/auth/start", "/manager/auth/finish", "/mcp"], "mode {mode}");
        assert!(records[7..].iter().all(|r| r.authorization.as_deref() != Some("Bearer token-2")));
        assert_eq!(records.last().unwrap().authorization.as_deref(), Some("Bearer token-3"));
    }
}
