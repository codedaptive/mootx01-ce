//! Writes a new backup record with the production steps.

use crate::{
    publish_backup_record, rename_no_replace, stage_temp, write_backup_record_with, InstallKeyBackup,
    MigrationResult,
};

/// Write a NEW backup record. The directory form creates the folder 0700 if
/// needed, then publishes the record through `write_backup_record_file_seamed`:
/// the bytes are staged in a hidden temp file (written, fsynced and closed, the
/// close result observed) and linked to the record name (or renamed to it, in a
/// folder without hard links; see below), so a crash mid-write
/// leaves a temp and never a short record under the name. The link fails rather
/// than replace an existing entry, so an existing record is never overwritten
/// and is reported as `InstallKeyExists` naming the record.
///
/// On unix, a folder that cannot hold a hard link (the link fails with `EPERM`,
/// `EXDEV`, `ENOTSUP` or `EOPNOTSUPP`) gets the record from a no-replace rename of the
/// staged temp instead (`rename_no_replace`), which is just as atomic and
/// refuses an existing entry the same way. On unix a folder that can hold neither is
/// refused with `InstallKeyUnavailable` naming the record and the
/// `backup_links_unsupported` phrase; nothing is written in place. See
/// `write_backup_record_seamed` for every outcome.
///
/// The registry form checks for an existing value first and then sets it;
/// the registry has no exclusive-create for values, so this is check-then-set.
/// The window only matters against a concurrent writer in the same user
/// session, which is the only principal a subkey this crate creates admits (an
/// existing subkey keeps the list it has).
pub(crate) fn write_backup_record(
    backup: &InstallKeyBackup,
    record_name: &str,
    directory_path: &str,
    key: &[u8],
) -> MigrationResult<()> {
    write_backup_record_with(
        backup,
        record_name,
        directory_path,
        key,
        stage_temp,
        publish_backup_record,
        rename_no_replace,
    )
}
