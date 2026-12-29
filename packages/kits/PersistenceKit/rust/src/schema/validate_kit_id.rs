//! `validate_kit_id`: the printable-ASCII rule for a kit ID.

use crate::error::{StorageError, StorageResult};

/// Keep kit ownership identical under Unicode-aware and byte-wise equality.
/// Requires a non-empty ID of UTF-8 bytes 0x21..=0x7e, with punctuation allowed.
pub(crate) fn validate_kit_id(kit_id: &str) -> StorageResult<()> {
    if !kit_id.is_empty() && kit_id.bytes().all(|byte| (0x21..=0x7e).contains(&byte)) {
        return Ok(());
    }
    Err(StorageError::ConstraintViolation {
        detail: "kit ID must be non-empty printable ASCII (0x21-0x7E)".to_string(),
    })
}
