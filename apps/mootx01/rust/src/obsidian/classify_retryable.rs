//! `classify_retryable`: whether an interruption reason is retryable.

/// Classify an interruption reason: is it retryable or terminal?
///
/// The retryability rules follow the contract's error-code table:
///   - vault-access-revoked   → retryable (re-mount / re-auth resolves it)
///   - permission-revoked     → retryable (user can re-grant)
///   - vault-authorization-missing → NOT retryable (needs explicit re-auth flow)
///   - vault-content-malformed     → NOT retryable (manual repair needed)
///   - unexpected-failure          → NOT retryable by default (conservative)
///   - sync-not-retryable          → NOT retryable (explicit terminal)
///   - internal-error              → NOT retryable (conservative)
///   - daemon-blocked              → NOT retryable (structural precondition unmet)
///   - anything else (unknown)     → NOT retryable (fail closed)
pub fn classify_retryable(reason: &str) -> bool {
    matches!(reason, "vault-access-revoked" | "permission-revoked")
}

#[cfg(test)]
#[path = "classify_retryable_tests.rs"]
mod tests;
