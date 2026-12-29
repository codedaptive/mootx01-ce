//! The backup record's atomic file write with every step injected.

use crate::{create_backup_temp, remove_abandoned_file, sync_folder, BackupFileError};
#[cfg(unix)]
use crate::{link_unsupported, rename_unsupported};
use std::path::Path;

/// Publish `bytes` as the backup record `record_name` in `folder`, atomically or
/// not at all: the record name only ever names nothing or a complete record,
/// and an entry already at the name is never replaced or followed. The three
/// steps and the temp's create are injected so the tests can fail each one:
/// `create_temp(path)` makes the temp owner-only and fails rather than reuse an
/// entry. Production passes `create_new_owner_only` from
/// `write_backup_record_with`, with `stage_temp`, `publish_backup_record` and
/// `rename_no_replace`.
///
/// 1. Stage: `create_backup_temp` makes the hidden temp
///    `.<record_name>.<16 hex>.tmp` with `create_temp` (production: 0600,
///    `O_EXCL`), and `stage(file, bytes)`
///    owns its file and writes, fsyncs and closes it. Every temp name taken is
///    `Exists`; any other failure, a close(2) error included, is `Io`.
/// 2. Publish: `publish(temp, final)` creates the record name as a hard link to
///    the temp and must fail rather than replace an entry. `AlreadyExists` is
///    `Exists`. On unix, an error `link_unsupported` accepts (`EPERM`, `EXDEV`,
///    `ENOTSUP`, `EOPNOTSUPP`: the folder cannot hold a hard link) turns to
///    `rename(temp, final)`, the no-replace rename, which is atomic and moves
///    the temp itself to the name: `AlreadyExists` from it is `Exists`, an
///    error `rename_unsupported` accepts (`ENOTSUP`, `EOPNOTSUPP`, `EINVAL`,
///    `ENOSYS`) is `NoAtomicPublish`, and any other is `Io`. Any other link
///    error is `Io`, and off unix every link error but `AlreadyExists` is, the
///    rename never being reached there.
/// 3. Every failure in steps 1 and 2 removes this write's temp, if one was made,
///    best effort. This write never touches the record name before the
///    publish, so the name is then as found: for `Exists` from the link or the
///    rename, the existing entry, kept; after any other failure, every temp name
///    taken included, whatever was there before, which is nothing when the
///    caller read no record. Nothing is ever written in place at the record
///    name.
/// 4. After a link the temp is unlinked. After a rename the temp name is
///    consumed and is not unlinked: an entry there now is not this write's.
///    Then the folder is fsynced (unix only, see `sync_folder`), so the new name
///    is on disk before the caller reports success. An unlink or fsync failure
///    is `Io` although the record is published: the complete new record stays,
///    and a later load reads it.
pub(crate) fn write_backup_record_file_seamed(
    folder: &Path,
    record_name: &str,
    bytes: &[u8],
    create_temp: impl FnMut(&Path) -> std::io::Result<std::fs::File>,
    stage: impl FnOnce(std::fs::File, &[u8]) -> std::io::Result<()>,
    publish: impl FnOnce(&Path, &Path) -> std::io::Result<()>,
    rename: impl FnOnce(&Path, &Path) -> std::io::Result<()>,
) -> Result<(), BackupFileError> {
    let (temp_path, temp) = create_backup_temp(folder, record_name, create_temp)?;
    if let Err(e) = stage(temp, bytes) {
        remove_abandoned_file(&temp_path);
        return Err(BackupFileError::Io(e));
    }
    let final_path = folder.join(record_name);
    // Ok(true): published by the link, the temp still to unlink. Ok(false):
    // published by the rename, which consumed the temp.
    let published: Result<bool, BackupFileError> = match publish(&temp_path, &final_path) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Err(BackupFileError::Exists),
        #[cfg(unix)]
        Err(e) if link_unsupported(&e) => match rename(&temp_path, &final_path) {
            Ok(()) => Ok(false),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                Err(BackupFileError::Exists)
            }
            Err(e) if rename_unsupported(&e) => Err(BackupFileError::NoAtomicPublish(e)),
            Err(e) => Err(BackupFileError::Io(e)),
        },
        Err(e) => Err(BackupFileError::Io(e)),
    };
    // Off unix no link error turns to the rename (see `rename_no_replace`).
    #[cfg(not(unix))]
    drop(rename);
    match published {
        Ok(true) => std::fs::remove_file(&temp_path).map_err(BackupFileError::Io)?,
        Ok(false) => {}
        Err(e) => {
            remove_abandoned_file(&temp_path);
            return Err(e);
        }
    }
    sync_folder(folder).map_err(BackupFileError::Io)
}
