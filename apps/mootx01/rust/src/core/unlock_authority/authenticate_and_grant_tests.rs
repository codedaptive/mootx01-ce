// codechi:test rit
use super::*;

/// `current_ms` returns a plausible epoch-millisecond timestamp
/// (after 2020-01-01 and before 2100-01-01).
#[test]
fn current_ms_is_plausible() {
    let ms = current_ms();
    assert!(ms > 1_577_836_800_000); // 2020-01-01 in ms
    assert!(ms < 4_102_444_800_000); // 2100-01-01 in ms
}

/// `parse_grant_response` parses a well-formed success response.
#[test]
fn parse_grant_response_success() {
    let body = br#"{"ok":true,"tier":"restricted","expiresAt":"2026-07-05T00:00:00Z"}"#;
    match parse_grant_response(body) {
        UnlockOutcome::Granted { expires_at_iso } => {
            assert_eq!(expires_at_iso, "2026-07-05T00:00:00Z");
        }
        other => panic!("expected Granted, got {:?}", other),
    }
}

/// `parse_grant_response` surfaces an error response cleanly.
#[test]
fn parse_grant_response_error() {
    let body = br#"{"ok":false,"error":"proof timestamp stale"}"#;
    match parse_grant_response(body) {
        UnlockOutcome::DaemonError(msg) => {
            assert!(msg.contains("stale"), "msg: {msg}");
        }
        other => panic!("expected DaemonError, got {:?}", other),
    }
}

/// `parse_grant_response` handles malformed JSON gracefully.
#[test]
fn parse_grant_response_malformed_json() {
    let body = b"not json at all";
    match parse_grant_response(body) {
        UnlockOutcome::DaemonError(_) => {} // expected
        other => panic!("expected DaemonError, got {:?}", other),
    }
}

/// `authenticate_and_grant` returns `NotConfigured` for the asked tier
/// when the sidecar is absent, before any prompt.
#[test]
fn authenticate_and_grant_not_configured() {
    let dir = tempfile::tempdir().expect("tempdir");
    let outcome = authenticate_and_grant(SensitivityTier::Restricted, dir.path());
    assert!(
        matches!(outcome, UnlockOutcome::NotConfigured(SensitivityTier::Restricted)),
        "{outcome:?}"
    );
}
