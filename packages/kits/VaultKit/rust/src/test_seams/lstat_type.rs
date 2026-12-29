//! `lstat_type`: the no-follow type check, for the integration tests.

use std::fs::FileType;
use std::path::Path;

use crate::error::VaultKitError;

/// The type of what is at `path`, links not followed, or `None`, through the
/// crate's `lstat_type`.
pub fn lstat_type(path: &Path) -> Result<Option<FileType>, VaultKitError> {
    crate::lstat_type::lstat_type(path)
}
