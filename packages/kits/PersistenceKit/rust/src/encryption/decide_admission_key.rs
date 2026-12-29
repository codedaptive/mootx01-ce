//! `decide_admission_key`: how the admission open keys a file, load-only.

use std::path::Path;

use super::{
    estate_encryption_error, install_key_path, install_key_path_occupied, key_directory,
    FileKeyDecision,
};
use crate::{StorageError, StorageResult};

pub(crate) fn decide_admission_key(
    db_path: &Path,
    configured_key: Option<&[u8]>,
    state: estate_encryption::EstateFileState,
) -> StorageResult<FileKeyDecision> {
    let directory = key_directory(db_path);
    match state {
        estate_encryption::EstateFileState::Plaintext => Ok(FileKeyDecision::Plaintext {
            pending: configured_key.is_some() || install_key_path_occupied(directory),
        }),
        estate_encryption::EstateFileState::Absent | estate_encryption::EstateFileState::Empty => {
            match configured_key {
                Some(key) => Ok(FileKeyDecision::Keyed(key.to_vec())),
                None if install_key_path_occupied(directory) => {
                    Ok(FileKeyDecision::Keyed(read_install_key_load_only(directory)?))
                }
                None => Ok(FileKeyDecision::Plaintext { pending: false }),
            }
        }
        estate_encryption::EstateFileState::Ciphertext => match configured_key {
            Some(key) => Ok(FileKeyDecision::Keyed(key.to_vec())),
            None => Ok(FileKeyDecision::Keyed(read_install_key_load_only(directory)?)),
        },
    }
}

/// Read `<directory>/db.key` without writing anything, for the admission open.
///
/// A key that cannot be read (absent, unreadable, the wrong length, or a link,
/// directory or other entry at the key path) is `BackendUnavailable`: the
/// reason names the key path, carries EstateEncryption's text, and says that
/// the admission open never restores or mints a key. A process-wide SQLite
/// initialization refusal stays `SqliteInitializeFailed` (R-272).
fn read_install_key_load_only(directory: &Path) -> StorageResult<Vec<u8>> {
    estate_encryption::read_install_key(directory).map_err(|e| match e {
        init @ estate_encryption::MigrationError::SqliteInitializeFailed { .. } => estate_encryption_error(init),
        other => StorageError::BackendUnavailable {
            reason: format!(
                "the install key at {} cannot be read for the admission open: {other}. \
                 The admission open never restores or mints a key; the ordinary open or \
                 `mootx01 upgrade` restores it from the backup record.",
                install_key_path(directory).display()
            ),
        },
    })
}
