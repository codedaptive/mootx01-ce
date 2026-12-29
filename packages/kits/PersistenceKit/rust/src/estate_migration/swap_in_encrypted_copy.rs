//! `swap_in_encrypted_copy`: swap the verified encrypted copy onto the estate path, retaining the plaintext files.

use std::path::Path;

use super::{LegacySwap, TrashItem};
use crate::StorageResult;

/// Swap the verified encrypted copy onto the canonical estate path, retaining
/// the plaintext original and its sidelined `-wal` / `-shm` siblings beside it.
///
/// Runs the crate's `swap_in_encrypted_copy_reporting` with the crate's
/// `default_trash`, which retains rather than trashes, and reports where the
/// original and each sibling now sit. Every one of those files is STILL
/// UNENCRYPTED, so a caller must surface all of them, not only the original.
pub fn swap_in_encrypted_copy(original: &Path, encrypted_copy: &Path) -> StorageResult<LegacySwap> {
    let trash: TrashItem = estate_encryption::default_trash();
    let files =
        estate_encryption::swap_in_encrypted_copy_reporting(original, encrypted_copy, &trash)
            .map_err(crate::encryption::estate_encryption_error)?;
    // The crate sets exactly one of the two original fields. The retaining
    // seam lands on `untrashed_original_path`; a trashed destination is
    // reported as it is. The last fallback only keeps the field total and is
    // not reached while the crate holds its exactly-one rule.
    let retained_original = files
        .trashed_original_url
        .or_else(|| files.untrashed_original_path.map(std::path::PathBuf::from))
        .unwrap_or_else(|| original.to_path_buf());
    Ok(LegacySwap { retained_original, siblings: files.siblings })
}
