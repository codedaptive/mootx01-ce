// grant_store_error_display.rs — the display text of `GrantStoreError`, which
// `GrantError::StorageFailure` carries as its reason.

use super::GrantStoreError;

/// One text per case. The two wire-form refusals show `fix_it` alone: it
/// already names the column and what the owner must do.
impl std::fmt::Display for GrantStoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CorruptRow(detail) => write!(f, "corrupt grant row: {detail}"),
            Self::CorruptIssuedAt { stored_text } => {
                write!(f, "grants.issued_at is not an ISO-8601 date: {stored_text}")
            }
            Self::StorageFailure(reason) => write!(f, "grant store storage failure: {reason}"),
            Self::InvalidRevocationTime { text } => {
                write!(f, "revocation time is not ISO-8601 text: {text}")
            }
            Self::LegacyWireForm { fix_it, .. } | Self::UnconvertedWireForm { fix_it, .. } => {
                f.write_str(fix_it)
            }
        }
    }
}

impl std::error::Error for GrantStoreError {}
