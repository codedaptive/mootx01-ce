// codechi:test zit
use std::time::UNIX_EPOCH;
use super::lane_connection_payload::LaneConnectionPayload;
use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_keep_alive_status::ManagerLaneKeepAliveStatus;
use super::manager_lane_outcome::ManagerLaneOutcome;

fn json(outcome: Option<ManagerLaneOutcome>, automatic: bool) -> serde_json::Value {
    let status = ManagerLaneKeepAliveStatus { outcome, checked_at: None, automatic };
    serde_json::from_slice(&LaneConnectionPayload::from_status(&status).to_json()).unwrap()
}
fn refusal(code: Option<&str>) -> ManagerLaneOutcome {
    ManagerLaneOutcome::Failed(ManagerLaneError::Refused { status: 400, code: code.map(str::to_owned) })
}

#[test]
fn not_checked_omits_nil_fields() {
    let status = ManagerLaneKeepAliveStatus { outcome: None, checked_at: None, automatic: true };
    assert_eq!(LaneConnectionPayload::from_status(&status).to_json(), br#"{"automatic":true,"state":"not_checked"}"#);
}
#[test]
fn connected_at_epoch_uses_milliseconds_utc() {
    let status = ManagerLaneKeepAliveStatus { outcome: Some(ManagerLaneOutcome::Connected), checked_at: Some(UNIX_EPOCH), automatic: true };
    assert_eq!(LaneConnectionPayload::from_status(&status).to_json(), br#"{"automatic":true,"checkedAt":"1970-01-01T00:00:00.000Z","state":"connected"}"#);
}
#[test]
fn throttle_includes_retry() {
    assert_eq!(json(Some(ManagerLaneOutcome::Failed(ManagerLaneError::Throttled { retry_after_seconds: Some(30) })), true), serde_json::json!({"automatic":true,"state":"refused","error":"throttled","retryAfterSeconds":30}));
}
#[test]
fn unverified_reports_automatic_false() {
    assert_eq!(json(Some(ManagerLaneOutcome::Failed(ManagerLaneError::DaemonNotVerified)), false), serde_json::json!({"automatic":false,"state":"refused","error":"daemon_not_verified"}));
}
#[test]
fn known_daemon_refusal_code_is_preserved() {
    assert_eq!(json(Some(refusal(Some("exchange_invalid"))), true)["error"], "exchange_invalid");
}
#[test]
fn unknown_daemon_refusal_code_is_redacted() {
    assert_eq!(json(Some(refusal(Some("visit_example_com_now"))), true)["error"], "refused");
}
#[test]
fn missing_daemon_refusal_code_is_refused() {
    assert_eq!(json(Some(refusal(None)), true)["error"], "refused");
}
#[test]
fn allowed_daemon_refusal_codes_are_preserved() {
    for code in ["lane_not_running", "lane_unreachable", "password_too_short", "password_not_set", "unauthorized", "setup_refused", "throttled", "busy", "unavailable", "bad_response", "weak_verifier", "daemon_not_verified", "credential_stale", "refused", "bad_request", "exchange_invalid", "token_required", "token_invalid", "bad_verifier", "not_in_scope", "forbidden_origin", "misdirected_request", "payload_too_large", "not_found", "method_not_allowed"] {
        assert_eq!(json(Some(refusal(Some(code))), true)["error"], code);
    }
}
