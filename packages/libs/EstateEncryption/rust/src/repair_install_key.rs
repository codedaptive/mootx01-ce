//! Explicit repair of the install key from its backup.

use crate::{repair_install_key_with, stage_temp, InstallKeyBackup, InstallKeyRepair, MigrationResult};
use std::path::Path;

/// Explicitly repair the install key using this directory's backup (R-79, R-200).
/// Never mints a key or changes the backup record: `key` must equal the record's
/// bytes before the key file is read or anything is written.
///
/// Checks run in this order; each refusal below leaves the key file untouched:
///
/// | order | key path | backup / supplied key | result |
/// |-------|----------|-----------------------|--------|
/// | 1 | link / directory / other | any | `InstallKeyPathOccupied` |
/// | 1 | cannot be inspected | any | `InstallKeyUnavailable`, `inspect: <os>` |
/// | 2 | regular or absent | unusable folder | same folder error as load |
/// | 2 | regular or absent | absent or unusable record | `InstallKeyUnavailable` at the record |
/// | 2 | regular or absent | record differs from `key`, including length | `InstallKeyBackupMismatch` |
/// | 3 | absent | record equals `key` | create at 0600 (`create_key_file`: always atomic, SPEC § 8.2; a key directory that cannot hold a hard link refuses with `InstallKeyUnavailable`, `key_links_unsupported`), `Recreated` |
/// | 3 | readable, 32 bytes, equals `key` | record equals `key` | no write, `Unchanged` |
/// | 3 | readable, 32 bytes, differs from `key` | record equals `key` | `InstallKeyBackupMismatch` |
/// | 3 | readable, wrong length | record equals `key` | replacement by rename at 0600, `Replaced` |
/// | 3 | unreadable | record equals `key` | `InstallKeyUnavailable` at the key path, `the key file cannot be read: <os>`, untouched |
///
/// Replacement stages, fsyncs and closes all key bytes in a new owner-only file
/// named `.db.key.repair-<16 lowercase hex random>` in the key directory
/// (`stage_temp`: a close(2) error fails the staging like a failed write). A final
/// `lstat` refuses a non-regular entry or an absent key path before the rename.
/// The rename then puts the staged file at `db.key`. On POSIX `rename(2)` replaces
/// the entry atomically, and the key directory is fsynced after it. On Windows
/// `std::fs::rename` replaces an existing file, and there is no directory fsync:
/// `sync_folder` does nothing off unix.
///
/// Operational failures while staging or publishing are `InstallKeyUnavailable`
/// with `repair: <os>`; a failed read is the table's key-file phrase. On unix a
/// directory-open or fsync failure after the rename is reported even though the
/// complete key is already installed. Any failure up to and including the rename
/// removes the staging temp, best effort.
///
/// The final `lstat` and rename are not a lock: another writer can change the
/// entry between them. Rename replaces a directory entry, never follows a link.
/// A crash before rename can leave a repair temp; removal refuses that extra
/// directory entry rather than sweeping it as a backup-record temp. The
/// `Recreated` row goes through `create_key_file`, whose `.db.key.create-*` temp a
/// crash can leave the same way, with the same refusal.
pub fn repair_install_key(
    directory: &Path,
    backup: &InstallKeyBackup,
    key: &[u8],
) -> MigrationResult<InstallKeyRepair> {
    repair_install_key_with(directory, backup, key, stage_temp, |temp, path| {
        std::fs::rename(temp, path)
    })
}
