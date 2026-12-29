use std::path::Path;

use estate_encryption::{detect_estate_file_state, EstateFileState};

use super::{
    key_directory, load_key, refuse_linked_empty_or_orphan, refuse_pre_encryption_orphan,
    InstallKeyBackup, InstallKeyRestore, InstallKeySource,
};
use crate::StorageResult;

pub fn restore_estate_install_key(
    db_path: &Path,
    backup: Option<&InstallKeyBackup>,
) -> StorageResult<InstallKeyRestore> {
    let _ = crate::sqlite::lstat_refusing_symlink(db_path)?;
    match detect_estate_file_state(db_path) {
        EstateFileState::Plaintext => Ok(InstallKeyRestore::NotNeeded),
        EstateFileState::Absent | EstateFileState::Empty => {
            refuse_pre_encryption_orphan(db_path)?;
            Ok(InstallKeyRestore::NotNeeded)
        }
        EstateFileState::Ciphertext => {
            refuse_linked_empty_or_orphan(db_path)?;
            match load_key(key_directory(db_path), backup)?.source {
                InstallKeySource::KeyFile => Ok(InstallKeyRestore::AlreadyPresent),
                InstallKeySource::RecreatedFromBackup | InstallKeySource::RestoredFromBackup => {
                    Ok(InstallKeyRestore::Restored)
                }
            }
        }
    }
}
