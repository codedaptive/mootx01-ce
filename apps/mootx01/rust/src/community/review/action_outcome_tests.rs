// codechi:test zut
use super::action_outcome;
use serde_json::json;

#[test]
fn outcome_with_reason_has_exact_envelope() {
    assert_eq!(action_outcome("refused", Some("a/b")), json!({
        "content":[{"type":"text", "text":"{\"outcome\":\"refused\",\"reason\":\"a\\/b\"}"}],
        "structuredContent":{"outcome":"refused", "reason":"a/b"}
    }));
}

#[test]
fn outcome_without_reason_omits_the_field() {
    assert_eq!(action_outcome("applied", None), json!({
        "content":[{"type":"text", "text":"{\"outcome\":\"applied\"}"}],
        "structuredContent":{"outcome":"applied"}
    }));
}
