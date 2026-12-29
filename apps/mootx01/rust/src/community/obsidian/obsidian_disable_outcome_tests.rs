// codechi:test zit
use super::ObsidianDisableOutcome;
use serde_json::json;

#[test]
fn disabled_only_envelope() {
    assert_eq!(ObsidianDisableOutcome::DisabledOnly.to_json(), json!({
        "content": [{"type":"text", "text":"{\"outcome\":\"disabledOnly\"}"}],
        "structuredContent": {"outcome":"disabledOnly"}
    }));
}

#[test]
fn disabled_and_removed_envelope() {
    assert_eq!(ObsidianDisableOutcome::DisabledAndRemoved.to_json(), json!({
        "content": [{"type":"text", "text":"{\"outcome\":\"disabledAndRemoved\"}"}],
        "structuredContent": {"outcome":"disabledAndRemoved"}
    }));
}

#[test]
fn failed_envelope() {
    assert_eq!(ObsidianDisableOutcome::Failed { reason: "unexpected-failure".into() }.to_json(), json!({
        "content": [{"type":"text", "text":"{\"outcome\":\"failed\",\"reason\":\"unexpected-failure\"}"}],
        "structuredContent": {"outcome":"failed", "reason":"unexpected-failure"}
    }));
}
