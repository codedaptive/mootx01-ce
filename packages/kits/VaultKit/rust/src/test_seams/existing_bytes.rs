//! `existing_bytes`: the export manifest's no-follow read, for the integration
//! tests.

use std::path::Path;

use crate::error::VaultKitError;

/// The manifest's bytes at `path`, or `None` when absent, through the crate's
/// `existing_bytes`.
pub fn existing_bytes(path: &Path) -> Result<Option<Vec<u8>>, VaultKitError> {
    crate::existing_bytes::existing_bytes(path)
}
