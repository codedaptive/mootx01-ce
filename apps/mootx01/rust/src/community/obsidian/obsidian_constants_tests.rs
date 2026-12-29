// codechi:test zut
use super::*;

#[test]
fn sidecar_names_match_swift() {
    assert_eq!(AUTHORIZATION_FILE, "obsidian-authorization.json");
    assert_eq!(STATE_FILE, "obsidian-state.json");
}

#[test]
fn reason_codes_match_swift() {
    assert_eq!(AUTHORIZATION_MISSING, "vault-authorization-missing");
    assert_eq!(ACCESS_REVOKED, "vault-access-revoked");
    assert_eq!(UNEXPECTED_FAILURE, "unexpected-failure");
    assert_eq!(NOT_RETRYABLE, "sync-not-retryable");
}
