//! The key-file create with the production opener and pin.

use crate::{create_key_file_seamed, open_key_create_temp, pin_owner_only, MigrationResult};
use std::path::Path;

/// `create_key_file_seamed` with the production opener (`open_key_create_temp`)
/// and owner-only pin (`owner_only_file::pin_owner_only`), the staging and the
/// publish still injected for the install-key tests. See
/// `create_key_file_seamed` for the steps and every outcome.
pub(crate) fn create_key_file_with(
    directory: &Path,
    key: &[u8],
    stage: impl FnOnce(std::fs::File, &[u8]) -> std::io::Result<()>,
    publish: impl FnOnce(&Path, &Path) -> std::io::Result<()>,
) -> MigrationResult<()> {
    create_key_file_seamed(
        directory,
        key,
        open_key_create_temp,
        pin_owner_only,
        stage,
        publish,
    )
}
