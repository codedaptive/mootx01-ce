// codechi:test zut
use super::classify_retryable;

/// vault-access-revoked is classified as retryable.
///
/// Re-mount or re-auth resolves this condition; the daemon should retry.
#[test]
fn c6_u10_vault_access_revoked_is_retryable() {
    assert!(classify_retryable("vault-access-revoked"));
}

/// permission-revoked is classified as retryable.
#[test]
fn c6_u11_permission_revoked_is_retryable() {
    assert!(classify_retryable("permission-revoked"));
}

/// vault-authorization-missing is classified as NOT retryable.
///
/// This requires an explicit re-auth flow — automatic retry would loop.
#[test]
fn c6_u12_vault_authorization_missing_not_retryable() {
    assert!(!classify_retryable("vault-authorization-missing"));
}

/// internal-error is classified as NOT retryable.
///
/// Conservative: unknown internal failure requires investigation.
#[test]
fn c6_u13_internal_error_not_retryable() {
    assert!(!classify_retryable("internal-error"));
}

/// Unknown/future error codes fail closed (not retryable).
#[test]
fn c6_u14_unknown_reason_not_retryable() {
    assert!(!classify_retryable("some-future-error-code"));
}
