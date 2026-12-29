//! The backup-record write with every directory-form OS step injected, so the
//! tests can fail each one on any host: the temp's create (its owner-only pin
//! included), the staging, the link and the no-replace rename.
//! `write_backup_record_with` passes the production create.

#[cfg(windows)]
use crate::windows_ffi;
#[cfg(unix)]
use crate::install_key_phrase;
use crate::{
    backup_record_location, encode_backup_record, ensure_backup_folder,
    write_backup_record_file_seamed, BackupFileError, InstallKeyBackup, MigrationError,
    MigrationResult,
};
use std::fs::File;
use std::io;
use std::path::Path;

/// Write a NEW backup record through the injected steps. `create_temp(path)`
/// creates the staging temp at `path` owner-only and fails rather than reuse an
/// entry (production: `create_new_owner_only`); `stage` writes, fsyncs and
/// closes the temp, `publish` links it to the record name, and `rename` is the
/// no-replace rename for a folder without hard links (production:
/// `stage_temp`, `publish_backup_record`, `rename_no_replace`). The registry
/// form takes none of them.
///
/// The directory form's outcomes, from `write_backup_record_file_seamed`,
/// with `<record>` the record's location:
///
/// | outcome | result |
/// |---------|--------|
/// | published | `Ok` |
/// | `Exists`: an entry at the name, found by the link or the rename and kept; or every temp name taken (`create_temp` answering `AlreadyExists` `BACKUP_TEMP_ATTEMPTS` times) | `InstallKeyExists` at `<record>` |
/// | `NoAtomicPublish(e)` (unix only): neither a hard link nor a no-replace rename | `InstallKeyUnavailable` at `<record>`, `backup_links_unsupported(e)` |
/// | `Io(e)`: any other failure, a failed temp create or owner-only pin and a staging close(2) error included | `InstallKeyUnavailable` at `<record>`, `write the key backup: <e>` |
///
/// What a failure means for each caller: `create_install_key` has already
/// written the key file, which stays, and returns the error;
/// `load_install_key` (good key file, absent record) returns it, reporting
/// `InstallKeyExists` as `InstallKeyUnavailable`; `repair_install_key` never
/// writes a record. A later load then reads the record name as it stands. After
/// `Exists` from the link or the rename that is the entry found there, which
/// the load reads like any record (used if it holds this key, otherwise a
/// mismatch or an unusable record). After an `Io` failure past the publish it
/// is the complete record, which the load reads. After any other failure,
/// every temp name taken included, nothing was published: a load that finds no
/// record retries the write and reports `InstallKeyUnavailable` until the
/// folder can hold the record.
///
/// Public at the crate root only under the test-only `test-seams` feature, for tests.
#[allow(clippy::too_many_arguments)]
pub fn write_backup_record_seamed(
    backup: &InstallKeyBackup,
    record_name: &str,
    directory_path: &str,
    key: &[u8],
    create_temp: impl FnMut(&Path) -> io::Result<File>,
    stage: impl FnOnce(File, &[u8]) -> io::Result<()>,
    publish: impl FnOnce(&Path, &Path) -> io::Result<()>,
    rename: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> MigrationResult<()> {
    let location = backup_record_location(backup, record_name);
    let record = encode_backup_record(key, directory_path);
    match backup {
        InstallKeyBackup::Directory(folder) => {
            ensure_backup_folder(folder)?;
            match write_backup_record_file_seamed(
                folder,
                record_name,
                &record,
                create_temp,
                stage,
                publish,
                rename,
            ) {
                Ok(()) => Ok(()),
                Err(BackupFileError::Exists) => {
                    Err(MigrationError::InstallKeyExists { path: location })
                }
                #[cfg(unix)]
                Err(BackupFileError::NoAtomicPublish(e)) => {
                    Err(MigrationError::InstallKeyUnavailable {
                        path: location,
                        detail: install_key_phrase::backup_links_unsupported(e),
                    })
                }
                Err(BackupFileError::Io(e)) => Err(MigrationError::InstallKeyUnavailable {
                    path: location,
                    detail: format!("write the key backup: {e}"),
                }),
            }
        }
        #[cfg(windows)]
        InstallKeyBackup::Registry { subkey } => {
            match windows_ffi::registry_read(subkey, record_name) {
                Ok(Some(_)) => return Err(MigrationError::InstallKeyExists { path: location }),
                Ok(None) => {}
                Err(detail) => {
                    return Err(MigrationError::InstallKeyUnavailable { path: location, detail })
                }
            }
            windows_ffi::registry_write(subkey, record_name, &record)
                .map_err(|detail| MigrationError::InstallKeyUnavailable { path: location, detail })
        }
    }
}
