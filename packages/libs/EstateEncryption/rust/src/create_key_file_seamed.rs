//! The key-file create with every OS step injected, so the tests can fail each
//! one on any host: the temp's open, its owner-only pin, the staging and the
//! publish. `create_key_file_with` passes the production opener and pin.

use crate::{
    classify_key_path, install_key_path, install_key_phrase, key_link_unsupported, path_occupied,
    remove_abandoned_file, sync_folder, KeyPathEntry, MigrationError, MigrationResult,
};
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

/// Write `key` as a new `db.key` in `directory` through the injected steps.
/// `open_temp(directory)` creates the staging temp and returns its path and
/// open file (production: `open_key_create_temp`); `pin(&file)` makes it
/// owner-only (production: `owner_only_file::pin_owner_only`); `stage(file,
/// bytes)` owns the temp's file and writes, fsyncs and closes it (production:
/// `stage_temp`, which reports a close(2) error); `publish(temp, key_path)` must
/// create `key_path` from `temp` without replacing an entry.
///
/// 1. The key directory is created if missing; a failure is
///    `InstallKeyUnavailable` at the key path, `create dir: <os>`.
/// 2. Stage: `open_temp` makes the temp (production: `.db.key.create-<16 hex>`,
///    `O_EXCL`, 0600 and `O_NOFOLLOW` on unix, an owner-only access list given
///    at creation on Windows), then the injected `pin` runs on it, then `stage`
///    writes, fsyncs and closes the temp, so a close(2) error fails the
///    staging too. Every staging failure, a failed open or pin included, is
///    `InstallKeyUnavailable`, `create: <os>`; once the temp exists it is
///    removed, best effort, and the key path is never touched.
/// 3. Publish with no replace. An `AlreadyExists` leaves the entry at the key
///    path as found and classifies it: a link, directory or other entry is
///    `InstallKeyPathOccupied`, anything else `InstallKeyExists`. An error saying
///    the key directory cannot hold a hard link (`key_link_unsupported`: on unix
///    EPERM, EXDEV, ENOTSUP or EOPNOTSUPP; on Windows an unsupported hard link)
///    has no fallback: it is `InstallKeyUnavailable` with the
///    `key_links_unsupported` phrase, and nothing is written at `db.key`. Any
///    other error is `create: <os>`. The temp is removed, best effort, after
///    every failed publish, so the key path is left as found: absent, or the
///    entry that was there, kept.
/// 4. After a successful publish the temp is unlinked and, on unix, the key
///    directory is fsynced (`sync_folder`). A failure of either is
///    `create: <os>` with the complete key already at `db.key`.
///
/// Public at the crate root only under the test-only `test-seams` feature, for tests.
pub fn create_key_file_seamed(
    directory: &Path,
    key: &[u8],
    open_temp: impl FnOnce(&Path) -> io::Result<(PathBuf, File)>,
    pin: impl FnOnce(&File) -> io::Result<()>,
    stage: impl FnOnce(File, &[u8]) -> io::Result<()>,
    publish: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> MigrationResult<()> {
    let path = install_key_path(directory);
    let unavailable = |e: io::Error| MigrationError::InstallKeyUnavailable {
        path: path.display().to_string(),
        detail: format!("create: {e}"),
    };
    std::fs::create_dir_all(directory).map_err(|e| MigrationError::InstallKeyUnavailable {
        path: path.display().to_string(),
        detail: format!("create dir: {e}"),
    })?;

    let (temp, file) = open_temp(directory).map_err(&unavailable)?;
    // `stage` owns the file from here: it closes it before the link and the
    // unlink, so both act on a closed file on every platform with the bytes on
    // disk, and its close(2) result fails the staging like a failed write. A
    // failed pin is reported as it is; the file is then dropped unwritten, and
    // that close goes unobserved because the pin's error is the one returned.
    let staged = match pin(&file) {
        Ok(()) => stage(file, key),
        Err(e) => {
            drop(file);
            Err(e)
        }
    };
    if let Err(e) = staged {
        remove_abandoned_file(&temp);
        return Err(unavailable(e));
    }

    if let Err(e) = publish(&temp, &path) {
        remove_abandoned_file(&temp);
        return Err(if key_link_unsupported(&e) {
            MigrationError::InstallKeyUnavailable {
                path: path.display().to_string(),
                detail: install_key_phrase::key_links_unsupported(e),
            }
        } else if e.kind() == io::ErrorKind::AlreadyExists {
            match classify_key_path(&path) {
                Ok(KeyPathEntry::Occupied(kind)) => path_occupied(&path, kind),
                _ => MigrationError::InstallKeyExists { path: path.display().to_string() },
            }
        } else {
            unavailable(e)
        });
    }
    std::fs::remove_file(&temp).map_err(&unavailable)?;
    sync_folder(directory).map_err(&unavailable)
}
