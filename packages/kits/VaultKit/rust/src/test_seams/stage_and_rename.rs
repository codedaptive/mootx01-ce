//! `stage_and_rename`: the exchange adapter's no-follow staged write, for the
//! integration tests.

use std::path::Path;

use crate::error::VaultKitError;

/// Write `data` through `stage` and publish it at `path` without replacing an
/// entry there, through the crate's `stage_and_rename::stage_and_rename`.
pub fn stage_and_rename(path: &Path, data: &[u8], stage: &Path) -> Result<(), VaultKitError> {
    crate::stage_and_rename::stage_and_rename(path, data, stage)
}
