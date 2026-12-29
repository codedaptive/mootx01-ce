//! The install-key repair with its file steps injected, so the tests can fail
//! each one on any host: the repair temp's owner-only pin, the staging and the
//! publish. `repair_install_key_with` passes the production pin.

use crate::{
    backup_record_location, classify_key_path, create_key_file, fnv1a64_hex, getrandom_bytes,
    install_key_path, install_key_phrase, owner_only_file, path_occupied, read_backup_record,
    read_no_follow, remove_abandoned_file, standardized_directory, sync_folder, BackupRecord,
    InstallKeyBackup, InstallKeyRepair, KeyPathEntry, MigrationError, MigrationResult,
    INSTALL_KEY_BYTE_COUNT,
};
use std::fs::File;
use std::io;
use std::path::Path;

/// The body of `repair_install_key` (see it for the checks and outcomes), with
/// the steps on the repair temp injected: `pin(&file)` makes the new temp
/// owner-only (production: `owner_only_file::pin_owner_only`), `stage(file,
/// bytes)` owns the temp's file and writes, fsyncs and closes it (production:
/// `stage_temp`, which reports a close(2) error), and `publish(temp, key_path)`
/// moves the staged temp onto `db.key` (production: `std::fs::rename`).
///
/// The temp, `.db.key.repair-<16 lowercase hex>`, is created by
/// `owner_only_file::create_new_unpinned`: owner-only from creation (on unix
/// mode 0600 with `O_NOFOLLOW`; on Windows an access list naming only the
/// user, inheritance off), and never an entry already at the name. Then `pin`
/// runs, then `stage`. A failure of any step up to and including the publish
/// is `InstallKeyUnavailable` at the key path, `repair: <error>` (a final
/// inspection that finds the key path absent or occupied has its own detail);
/// a temp that was created is removed, best effort, and `db.key` is left as
/// found.
///
/// Public at the crate root only under the test-only `test-seams` feature, for tests.
pub fn repair_install_key_seamed(
    directory: &Path,
    backup: &InstallKeyBackup,
    key: &[u8],
    pin: impl FnOnce(&File) -> io::Result<()>,
    stage: impl FnOnce(File, &[u8]) -> io::Result<()>,
    publish: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> MigrationResult<InstallKeyRepair> {
    let path = install_key_path(directory);
    let key_present = match classify_key_path(&path) {
        Ok(KeyPathEntry::Occupied(kind)) => return Err(path_occupied(&path, kind)),
        Ok(KeyPathEntry::Absent) => false,
        Ok(KeyPathEntry::Regular) => true,
        Err(e) => {
            return Err(MigrationError::InstallKeyUnavailable {
                path: path.display().to_string(),
                detail: format!("inspect: {e}"),
            })
        }
    };

    let directory_path = standardized_directory(directory)?;
    let record_name = fnv1a64_hex(directory_path.as_bytes());
    let location = backup_record_location(backup, &record_name);
    match read_backup_record(backup, &record_name, &directory_path)? {
        BackupRecord::Absent => {
            return Err(MigrationError::InstallKeyUnavailable {
                path: location,
                detail: install_key_phrase::RECORD_ABSENT.to_string(),
            })
        }
        BackupRecord::Unusable(detail) => {
            return Err(MigrationError::InstallKeyUnavailable { path: location, detail })
        }
        BackupRecord::Present(saved) if saved != key => {
            return Err(MigrationError::InstallKeyBackupMismatch {
                path: path.display().to_string(),
                backup: location,
            })
        }
        BackupRecord::Present(_) => {}
    }

    if !key_present {
        create_key_file(directory, key)?;
        return Ok(InstallKeyRepair::Recreated);
    }
    // A file that cannot be read may hold a valid key that differs from the
    // record, so it is refused untouched; only a readable wrong-length file is
    // replaced.
    let bytes = read_no_follow(&path, u64::MAX).map_err(|e| MigrationError::InstallKeyUnavailable {
        path: path.display().to_string(),
        detail: install_key_phrase::key_file_unreadable(e),
    })?;
    if bytes.len() == INSTALL_KEY_BYTE_COUNT {
        if bytes == key {
            return Ok(InstallKeyRepair::Unchanged);
        }
        return Err(MigrationError::InstallKeyBackupMismatch {
            path: path.display().to_string(),
            backup: location,
        });
    }

    let repair_error = |e: io::Error| MigrationError::InstallKeyUnavailable {
        path: path.display().to_string(),
        detail: format!("repair: {e}"),
    };
    let mut random = [0_u8; 8];
    getrandom_bytes(&mut random).map_err(|detail| MigrationError::InstallKeyUnavailable {
        path: path.display().to_string(),
        detail: format!("repair: {detail}"),
    })?;
    let temp = directory.join(format!(".db.key.repair-{:016x}", u64::from_be_bytes(random)));
    let file = owner_only_file::create_new_unpinned(&temp).map_err(&repair_error)?;
    let replace_result = (|| {
        // A failed pin returns here and the file is dropped unwritten; that
        // close goes unobserved because the pin's error is the one reported.
        pin(&file).map_err(&repair_error)?;
        // `stage` writes, fsyncs and closes the temp, so the final `lstat` and
        // the rename act on a closed file with the key on disk, and a close(2)
        // error fails the repair like a failed write.
        stage(file, key).map_err(&repair_error)?;

        match classify_key_path(&path).map_err(&repair_error)? {
            KeyPathEntry::Regular => {}
            KeyPathEntry::Occupied(kind) => return Err(path_occupied(&path, kind)),
            KeyPathEntry::Absent => {
                return Err(MigrationError::InstallKeyUnavailable {
                    path: path.display().to_string(),
                    detail: "the key file changed during repair".to_string(),
                })
            }
        }
        publish(&temp, &path).map_err(&repair_error)
    })();
    if let Err(error) = replace_result {
        remove_abandoned_file(&temp);
        return Err(error);
    }
    // The publish succeeded, so there is no temp name left to remove. On unix a
    // directory-sync failure is reported even though the complete key is in
    // place; off unix sync_folder does nothing and cannot fail.
    sync_folder(directory).map_err(&repair_error)?;
    Ok(InstallKeyRepair::Replaced)
}
