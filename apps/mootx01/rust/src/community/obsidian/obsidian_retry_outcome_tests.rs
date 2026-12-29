// codechi:test zit
use super::ObsidianRetryOutcome;
use serde_json::json;

#[test]
fn restarted_envelope() {
    assert_eq!(ObsidianRetryOutcome::Restarted.to_json(), json!({
        "content": [{"type":"text", "text":"{\"outcome\":\"restarted\"}"}],
        "structuredContent": {"outcome":"restarted"}
    }));
}

#[test]
fn refused_envelope() {
    assert_eq!(ObsidianRetryOutcome::Refused { reason: "sync-not-retryable".into() }.to_json(), json!({
        "content": [{"type":"text", "text":"{\"outcome\":\"refused\",\"reason\":\"sync-not-retryable\"}"}],
        "structuredContent": {"outcome":"refused", "reason":"sync-not-retryable"}
    }));
}

#[test]
fn failed_envelope() {
    assert_eq!(ObsidianRetryOutcome::Failed { reason: "unexpected-failure".into() }.to_json(), json!({
        "content": [{"type":"text", "text":"{\"outcome\":\"failed\",\"reason\":\"unexpected-failure\"}"}],
        "structuredContent": {"outcome":"failed", "reason":"unexpected-failure"}
    }));
}
