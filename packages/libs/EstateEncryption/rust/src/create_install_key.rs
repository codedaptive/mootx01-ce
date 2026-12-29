//! Creates the first install key of a directory and its backup record.

use crate::{
    backup_record_exists, backup_record_location, classify_key_path, create_key_file,
    encrypted_estate_in, ensure_backup_folder, fnv1a64_hex, getrandom_bytes, install_key_path,
    path_occupied, standardized_directory, write_backup_record, InstallKeyBackup, KeyPathEntry,
    MigrationError, MigrationResult, INSTALL_KEY_BYTE_COUNT,
};
use std::path::Path;

/// Create the FIRST install key for `directory` and its backup record, and
/// return the key. Called by the installer / first-encryption path only (K-4).
///
/// The steps run in this order (SPEC § 8.6):
/// 1. The key path. A regular file refuses with `InstallKeyExists`; a link,
///    directory or other entry refuses with `InstallKeyPathOccupied` (K-3).
/// 2. The backup record for the directory's record name. Any record there,
///    this directory's or another's, refuses with `InstallKeyExists` naming it
///    (K-1). An existing backup folder is validated here and never created: a
///    missing folder holds no record.
/// 3. The key directory is scanned for an encrypted estate (R-78): an
///    `estate.json` manifest recording `"encryption": "encrypted"`, or a
///    `*.sqlite` estate database that classifies `Ciphertext`, refuses with
///    `InstallKeyMissingForEncryptedEstate`. Other entries do not block. A
///    listing or a manifest read that fails refuses with `InstallKeyUnavailable`.
/// 4. The backup folder is created 0700 if missing, the key file is written at
///    0600 (`create_key_file`: a staged temp published by a hard link that never
///    replaces an entry, so `db.key` is never short, with no exception: SPEC
///    § 8.2), then the backup record is written. A key directory that cannot
///    hold a hard link has no fallback: the create refuses with
///    `InstallKeyUnavailable` and the `key_links_unsupported` phrase, writing
///    neither the key file nor the record.
///
/// Steps 1 to 3 write nothing. The backup folder is created and checked before
/// the key file, so a folder that cannot be made or that others can reach leaves
/// no key file. A record write that fails after the key file is written leaves
/// the key file in place, and a later `load_install_key` reads the record name
/// as the failure left it:
/// - Absent, after a failure before the publish (staging, for example a full
///   disk or a close(2) error; a link or rename error other than
///   `AlreadyExists`; every temp name taken): no record exists, and every later
///   load retries the write and reports the failure as `InstallKeyUnavailable`
///   until the folder can hold the record.
/// - The entry the link or the rename found there (`AlreadyExists`: another
///   writer's record, published after step 2): the create is
///   `InstallKeyExists` naming it, the entry is kept untouched, and a later
///   load reads it like any record, returning the key file when it holds this
///   key and otherwise reporting `InstallKeyBackupMismatch` or the unusable
///   record.
/// - The complete record, after a failure past the publish (the temp's unlink
///   or the folder fsync): a later load reads it and returns the key file.
///
/// On unix, a backup folder on a filesystem without hard links does not fail
/// where it can rename without replacing: the record is published by that rename there
/// (`write_backup_record_file_seamed`). On unix a folder that can do neither fails
/// before the publish with nothing at the record name: the record write refuses
/// with `InstallKeyUnavailable` and the `backup_links_unsupported` phrase,
/// leaving
/// the key file in place, and every later load refuses the same way until the
/// folder can hold the record.
pub fn create_install_key(directory: &Path, backup: &InstallKeyBackup) -> MigrationResult<Vec<u8>> {
    let path = install_key_path(directory);
    let directory_path = standardized_directory(directory)?;
    let record_name = fnv1a64_hex(directory_path.as_bytes());

    match classify_key_path(&path) {
        Ok(KeyPathEntry::Absent) => {}
        Ok(KeyPathEntry::Regular) => {
            return Err(MigrationError::InstallKeyExists { path: path.display().to_string() })
        }
        Ok(KeyPathEntry::Occupied(kind)) => return Err(path_occupied(&path, kind)),
        Err(e) => {
            return Err(MigrationError::InstallKeyUnavailable {
                path: path.display().to_string(),
                detail: format!("inspect: {e}"),
            })
        }
    }
    if backup_record_exists(backup, &record_name)? {
        return Err(MigrationError::InstallKeyExists {
            path: backup_record_location(backup, &record_name),
        });
    }
    // R-78: a new key cannot open an estate that an older key encrypted, so no
    // key is made over a directory that holds one. This runs before the backup
    // folder is created, so the refusal leaves no folder behind.
    if let Some(estate) = encrypted_estate_in(directory)? {
        return Err(MigrationError::InstallKeyMissingForEncryptedEstate {
            path: path.display().to_string(),
            backup: backup_record_location(backup, &record_name),
            estate,
        });
    }

    // A missing backup folder is created 0700 BEFORE the key file is written.
    // A folder that cannot be made, or that others can reach, is refused here,
    // so it leaves no key file behind. A record write that fails after the key
    // file is written leaves that file in place. A failure before the publish
    // that leaves the record name absent (staging, a link or rename error
    // other than `AlreadyExists`, every temp name taken, or a folder that can
    // hold neither a hard link nor a no-replace rename,
    // `backup_links_unsupported`) leaves no record: every later load retries
    // the write and reports the failure as `InstallKeyUnavailable` until the
    // folder can hold the record. `AlreadyExists` at the link or the rename
    // keeps the entry found there, and a later load reads it like any record.
    // After the publish (the temp's unlink or the folder fsync failed) the
    // complete record stays and a later load reads it. The record is never
    // written in place. An existing folder was already validated by
    // `backup_record_exists`. Outcomes are specified in SPEC §8.6.
    match backup {
        InstallKeyBackup::Directory(folder) => ensure_backup_folder(folder)?,
        // The registry form has no folder: `windows_ffi::open` creates an
        // absent subkey owner-only, or refuses before anything is written.
        #[cfg(windows)]
        InstallKeyBackup::Registry { .. } => {}
    }

    let mut key = vec![0u8; INSTALL_KEY_BYTE_COUNT];
    getrandom_bytes(&mut key).map_err(|detail| MigrationError::InstallKeyUnavailable {
        path: path.display().to_string(),
        detail,
    })?;
    create_key_file(directory, &key)?;
    write_backup_record(backup, &record_name, &directory_path, &key)?;
    Ok(key)
}
