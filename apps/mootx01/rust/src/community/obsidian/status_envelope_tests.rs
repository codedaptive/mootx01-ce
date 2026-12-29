// codechi:test zit
use super::*;
use serde_json::json;

#[test]
fn blocked_without_checkpoint_is_the_envelope_of_its_state() {
    let status = ObsidianStatus::Blocked { reason: "daemon-blocked".into(), checkpoint_at: None, record_count: None };
    assert_eq!(
        status_envelope(&status),
        json!({
            "content": [{"type": "text", "text": r#"{"reason":"daemon-blocked","state":"blocked"}"#}],
            "structuredContent": {"reason": "daemon-blocked", "state": "blocked"},
        })
    );
}

#[test]
fn idle_carries_both_checkpoint_fields() {
    let status =
        ObsidianStatus::Idle { checkpoint_at: Some("2025-11-16T13:33:20.000Z".into()), record_count: Some(3) };
    assert_eq!(
        status_envelope(&status)["structuredContent"],
        json!({"checkpointAt": "2025-11-16T13:33:20.000Z", "recordCount": 3, "state": "idle"})
    );
}
