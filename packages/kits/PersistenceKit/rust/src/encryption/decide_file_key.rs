use std::path::Path;

use super::{
    install_key_path_occupied, key_directory, load_key, refuse_linked_empty_or_orphan,
    refuse_pre_encryption_orphan, FileKeyDecision, InstallKeyBackup,
};
use crate::StorageResult;

pub(crate) fn decide_file_key(
    db_path: &Path,
    state: estate_encryption::EstateFileState,
    configured_key: Option<&[u8]>,
    backup: Option<&InstallKeyBackup>,
) -> StorageResult<FileKeyDecision> {
    let directory = key_directory(db_path);
    match state {
        estate_encryption::EstateFileState::Plaintext => Ok(FileKeyDecision::Plaintext {
            pending: configured_key.is_some() || install_key_path_occupied(directory),
        }),
        estate_encryption::EstateFileState::Absent | estate_encryption::EstateFileState::Empty => {
            refuse_pre_encryption_orphan(db_path)?;
            new_database_key(directory, configured_key, backup)
        }
        estate_encryption::EstateFileState::Ciphertext => {
            refuse_linked_empty_or_orphan(db_path)?;
            match configured_key {
                Some(key) => Ok(FileKeyDecision::Keyed(key.to_vec())),
                None => Ok(FileKeyDecision::Keyed(load_key(directory, backup)?.key)),
            }
        }
    }
}

fn new_database_key(
    directory: &Path,
    configured_key: Option<&[u8]>,
    backup: Option<&InstallKeyBackup>,
) -> StorageResult<FileKeyDecision> {
    if let Some(key) = configured_key {
        Ok(FileKeyDecision::Keyed(key.to_vec()))
    } else if install_key_path_occupied(directory) {
        Ok(FileKeyDecision::Keyed(load_key(directory, backup)?.key))
    } else {
        Ok(FileKeyDecision::Plaintext { pending: false })
    }
}
