//! `publish_exclusive`; named `publish_by_link.rs`, not `publish_exclusive.rs`, so the folder module does not repeat its own name (clippy `module_inception`).

use super::publish_exclusive_with;
use crate::error::VaultKitError;
use std::path::Path;

/// Publish the synced `stage` (holding `data`) at `path` by hard link, then
/// remove `stage`. Where the filesystem has no hard links, `path` is created
/// exclusively and `data` written into it instead (see `publish_exclusive_with`).
pub(crate) fn publish_exclusive(data: &[u8], stage: &Path, path: &Path) -> Result<(), VaultKitError> {
    publish_exclusive_with(data, stage, path, &|from, to| std::fs::hard_link(from, to))
}
