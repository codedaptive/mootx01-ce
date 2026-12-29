// codechi:test zit
use super::ObsidianEnableOutcome;
use serde_json::json;

#[test]
fn enabled_envelope() {
    assert_eq!(ObsidianEnableOutcome::Enabled.to_json(), json!({
        "content": [{"type":"text", "text":"{\"outcome\":\"enabled\"}"}],
        "structuredContent": {"outcome":"enabled"}
    }));
}

#[test]
fn refused_envelope() {
    assert_eq!(ObsidianEnableOutcome::Refused { reason: "vault-authorization-missing".into() }.to_json(), json!({
        "content": [{"type":"text", "text":"{\"outcome\":\"refused\",\"reason\":\"vault-authorization-missing\"}"}],
        "structuredContent": {"outcome":"refused", "reason":"vault-authorization-missing"}
    }));
}

#[test]
fn failed_envelope() {
    assert_eq!(ObsidianEnableOutcome::Failed { reason: "unexpected-failure".into() }.to_json(), json!({
        "content": [{"type":"text", "text":"{\"outcome\":\"failed\",\"reason\":\"unexpected-failure\"}"}],
        "structuredContent": {"outcome":"failed", "reason":"unexpected-failure"}
    }));
}
