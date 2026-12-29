// codechi:test zut
use super::receipt;
use serde_json::json;

#[test]
fn receipt_has_exact_fields_and_values() {
    assert_eq!(receipt("session", "2026-08-23T09:00:00.000Z", "done/now"), json!({
        "sessionID":"session", "completedAt":"2026-08-23T09:00:00.000Z", "summary":"done/now"
    }));
}
