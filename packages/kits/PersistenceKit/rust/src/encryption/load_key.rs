use std::path::Path;

use super::{estate_encryption_error, load_install_key, InstallKeyBackup, LoadedInstallKey};
use crate::StorageResult;

pub(crate) fn load_key(
    directory: &Path,
    backup: Option<&InstallKeyBackup>,
) -> StorageResult<LoadedInstallKey> {
    let resolved;
    let backup = match backup {
        Some(b) => b,
        None => {
            resolved = InstallKeyBackup::platform_default().map_err(estate_encryption_error)?;
            &resolved
        }
    };
    load_install_key(directory, backup).map_err(estate_encryption_error)
}
