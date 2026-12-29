//! `ensure_install_key`: the shared per-install SQLCipher whole-file key, read or minted at startup.

use estate_encryption::MigrationError;
use std::path::Path;

use super::install_key_scan_error;
use crate::{create_install_key, load_install_key, InstallKeyBackup, StorageResult};

pub fn ensure_install_key(estates_dir: &Path, backup: &InstallKeyBackup) -> StorageResult<Vec<u8>> {
    let loaded = match load_install_key(estates_dir, backup) {
        Err(MigrationError::InstallKeyUnrecoverable { .. }) => match create_install_key(estates_dir, backup) {
            Err(MigrationError::InstallKeyExists { .. }) => load_install_key(estates_dir, backup),
            created => return created.map_err(install_key_scan_error),
        },
        loaded => loaded,
    };
    loaded.map(|loaded| loaded.key).map_err(install_key_scan_error)
}
