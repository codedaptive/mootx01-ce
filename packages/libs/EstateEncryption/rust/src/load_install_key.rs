//! Loads the install key of a directory, restoring from its backup.

use crate::{
    backup_record_location, classify_key_path, create_key_file, fnv1a64_hex, install_key_path,
    install_key_phrase, path_occupied, read_backup_record, read_no_follow, standardized_directory,
    write_backup_record, BackupRecord, InstallKeyBackup, InstallKeySource, KeyPathEntry,
    LoadedInstallKey, MigrationError, MigrationResult, INSTALL_KEY_BYTE_COUNT,
};
use std::path::Path;

/// Load the install key for `directory`. NEVER creates a first key (K-4): that
/// is `create_install_key`, called by the installer / first-encryption path only.
///
/// The key path is classified with `lstat` and never followed (K-2):
///
/// | key path                      | backup             | result                          |
/// |-------------------------------|--------------------|---------------------------------|
/// | link / directory / other      | any                | `InstallKeyPathOccupied`        |
/// | regular, readable, 32 bytes   | absent             | backup written, `KeyFile`       |
/// | regular, readable, 32 bytes   | same bytes         | `KeyFile`                       |
/// | regular, readable, 32 bytes   | different bytes    | `InstallKeyBackupMismatch`      |
/// | unreadable or wrong length    | good               | `RestoredFromBackup`, file kept |
/// | absent                        | good               | file recreated, `RecreatedFromBackup` |
/// | unreadable / wrong / absent   | absent / unusable  | `InstallKeyUnrecoverable`       |
///
/// A good key file with a backup record that exists but cannot be used (it
/// cannot be read, is not a regular file, or belongs to another directory) is
/// a loud `InstallKeyUnavailable` naming the record: the record cannot be
/// replaced (it is never overwritten), and silently running without a usable
/// backup would defeat K-5. A backup folder that other users can reach is the
/// same loud error, on every row, before anything is read from it.
pub fn load_install_key(
    directory: &Path,
    backup: &InstallKeyBackup,
) -> MigrationResult<LoadedInstallKey> {
    let path = install_key_path(directory);
    let directory_path = standardized_directory(directory)?;
    let record_name = fnv1a64_hex(directory_path.as_bytes());
    let location = backup_record_location(backup, &record_name);

    // The key file as found: good, present-but-unusable (with why), or absent.
    enum KeyFile {
        Good(Vec<u8>),
        Unusable(String),
        Absent,
    }
    // The key path is classified BEFORE the backup is touched: K-3 makes an
    // occupied path a failure whatever the backup holds, so a backup problem
    // must never mask it.
    let key_present = match classify_key_path(&path) {
        Ok(KeyPathEntry::Occupied(kind)) => return Err(path_occupied(&path, kind)),
        Ok(KeyPathEntry::Absent) => false,
        Ok(KeyPathEntry::Regular) => true,
        // Only "not found" is absent. Any other lstat failure (EACCES on a
        // parent, ENOTDIR) is a reason the caller must fix, the same loud
        // error as `create_install_key`.
        Err(e) => {
            return Err(MigrationError::InstallKeyUnavailable {
                path: path.display().to_string(),
                detail: format!("inspect: {e}"),
            })
        }
    };

    // The backup folder is checked next, before the key file is read: a folder
    // other users can reach (or a link, or not a directory) is a loud
    // `InstallKeyUnavailable` on every row, including the ones that would
    // otherwise end in `InstallKeyUnrecoverable`.
    let record = read_backup_record(backup, &record_name, &directory_path)?;

    let key_file = if !key_present {
        KeyFile::Absent
    } else {
        match read_no_follow(&path, u64::MAX) {
            Ok(bytes) if bytes.len() == INSTALL_KEY_BYTE_COUNT => KeyFile::Good(bytes),
            Ok(bytes) => KeyFile::Unusable(install_key_phrase::key_file_length(bytes.len())),
            Err(e) => KeyFile::Unusable(install_key_phrase::key_file_unreadable(e)),
        }
    };

    match (key_file, record) {
        (KeyFile::Good(key), BackupRecord::Absent) => {
            write_backup_record(backup, &record_name, &directory_path, &key).map_err(|e| {
                match e {
                    // A record that appeared after it was read as absent (a
                    // concurrent writer) is never overwritten; a load reports
                    // it as an unusable backup rather than as "exists". Every
                    // temp name taken is the same `InstallKeyExists` and takes
                    // this arm too, with this detail, although nothing is then
                    // at the record name.
                    MigrationError::InstallKeyExists { path } => {
                        MigrationError::InstallKeyUnavailable {
                            path,
                            detail: "a backup record appeared while the key was being backed \
                                     up; it is never overwritten"
                                .to_string(),
                        }
                    }
                    other => other,
                }
            })?;
            Ok(LoadedInstallKey { key, source: InstallKeySource::KeyFile })
        }
        (KeyFile::Good(key), BackupRecord::Present(saved)) => {
            if key == saved {
                Ok(LoadedInstallKey { key, source: InstallKeySource::KeyFile })
            } else {
                Err(MigrationError::InstallKeyBackupMismatch {
                    path: path.display().to_string(),
                    backup: location,
                })
            }
        }
        // A good key with a record that cannot be used for this directory:
        // loud, naming the record. It is never overwritten (a record is
        // published by a no-replace hard link or, where the folder cannot hold
        // a link, a no-replace rename, and neither replaces an entry), and
        // running on without a usable backup would defeat K-5.
        (KeyFile::Good(_), BackupRecord::Unusable(detail)) => {
            Err(MigrationError::InstallKeyUnavailable { path: location, detail })
        }
        (KeyFile::Absent, BackupRecord::Present(saved)) => {
            // K-6: an ABSENT key path is the only key-file write load allows.
            create_key_file(directory, &saved)?;
            Ok(LoadedInstallKey { key: saved, source: InstallKeySource::RecreatedFromBackup })
        }
        (KeyFile::Unusable(_), BackupRecord::Present(saved)) => {
            // K-6 + K-2: the unreadable file stays exactly as found.
            Ok(LoadedInstallKey { key: saved, source: InstallKeySource::RestoredFromBackup })
        }
        // K-7: neither copy is usable. Never create.
        (unusable, backup_state) => {
            let key_detail = match unusable {
                KeyFile::Unusable(detail) => detail,
                _ => install_key_phrase::KEY_FILE_ABSENT.to_string(),
            };
            // Detail shape: "<key-file detail>; <backup detail>".
            let backup_detail = match backup_state {
                BackupRecord::Unusable(detail) => detail,
                _ => install_key_phrase::RECORD_ABSENT.to_string(),
            };
            Err(MigrationError::InstallKeyUnrecoverable {
                path: path.display().to_string(),
                backup: location,
                detail: format!("{key_detail}; {backup_detail}"),
            })
        }
    }
}
