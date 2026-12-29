// codechi:test rit
use super::PersistedSyncState;
use serde_json::json;

#[test]
fn default_is_disabled_with_nothing_else() {
    assert_eq!(serde_json::to_value(PersistedSyncState::default()).unwrap(), json!({"enabled": false}));
}

#[test]
fn writes_and_reads_every_swift_key() {
    let state = PersistedSyncState {
        checkpoint_at: Some("2025-11-16T13:33:20.000Z".into()),
        enabled: true,
        interrupted_reason: Some("vault-access-revoked".into()),
        interrupted_retryable: Some(true),
        record_count: Some(4),
    };
    let file = json!({"checkpointAt":"2025-11-16T13:33:20.000Z", "enabled":true,
                      "interruptedReason":"vault-access-revoked", "interruptedRetryable":true, "recordCount":4});
    assert_eq!(serde_json::to_value(&state).unwrap(), file);
    assert_eq!(serde_json::from_value::<PersistedSyncState>(file).unwrap(), state);
}

#[test]
fn null_optionals_read_as_absent() {
    let file = json!({"enabled":true, "checkpointAt":null, "recordCount":null, "interruptedReason":null, "interruptedRetryable":null});
    assert_eq!(serde_json::from_value::<PersistedSyncState>(file).unwrap(), PersistedSyncState { enabled: true, ..Default::default() });
}

#[test]
fn a_missing_enabled_key_makes_the_file_unreadable() {
    assert!(serde_json::from_value::<PersistedSyncState>(json!({"recordCount": 3})).is_err());
}
