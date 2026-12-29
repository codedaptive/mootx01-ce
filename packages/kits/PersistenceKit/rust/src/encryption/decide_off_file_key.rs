use std::path::Path;

use super::{refuse_linked_empty_or_orphan, refuse_pre_encryption_orphan, FileKeyDecision};
use crate::{StorageError, StorageResult};

pub(crate) fn decide_off_file_key(
    db_path: &Path,
    state: estate_encryption::EstateFileState,
) -> StorageResult<FileKeyDecision> {
    match state {
        estate_encryption::EstateFileState::Plaintext => Ok(FileKeyDecision::Plaintext { pending: false }),
        estate_encryption::EstateFileState::Absent | estate_encryption::EstateFileState::Empty => {
            refuse_pre_encryption_orphan(db_path)?;
            Ok(FileKeyDecision::Plaintext { pending: false })
        }
        estate_encryption::EstateFileState::Ciphertext => {
            refuse_linked_empty_or_orphan(db_path)?;
            Err(StorageError::BackendUnavailable {
                reason: format!(
                    "estate at {} is not a plaintext SQLite file (encrypted, or not a database) \
                     and encryption is off, so no key is loaded; open it with its key.",
                    db_path.display()
                ),
            })
        }
    }
}
