// issue_grant_result.rs — IssueGrantResult, a grant and its scope key, with a
// Debug that redacts the key.

use super::Grant;

/// The result of issuing a grant.
///
/// `scope_key` is `Some` for modes 2, 3, and 4 (returned to the caller) and
/// `None` for mode 1 (held in the vault, never returned).
///
/// Debug is implemented manually to redact `scope_key` — the raw key bytes
/// must never appear in logs or debug output.
pub struct IssueGrantResult {
    pub grant: Grant,
    pub scope_key: Option<Vec<u8>>,
}

/// Manually implemented Debug that redacts the `scope_key` field.
///
/// The scope key bytes must never appear in logs, debug output, or panic
/// messages. `scope_key` is replaced by `"<REDACTED>"` regardless of
/// whether it is `Some` or `None`.
impl std::fmt::Debug for IssueGrantResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IssueGrantResult")
            .field("grant", &self.grant)
            .field("scope_key", &"<REDACTED>")
            .finish()
    }
}
