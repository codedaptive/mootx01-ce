//! The production publish of a backup record: a hard link.

use std::path::Path;

/// The production publish for `write_backup_record_file_seamed`: create
/// `final_path` as a hard link to `temp`. A hard link, not `std::fs::rename`: a
/// rename replaces an existing entry at the name, a link fails with
/// `AlreadyExists` on a regular record, a directory, or a link (dangling or
/// not). That failure keeps the link from ever overwriting an existing backup
/// record. A filesystem or process that cannot make a hard link fails here too,
/// with one of the four errnos that `link_unsupported` names;
/// `write_backup_record_file_seamed` answers those with a no-replace rename of
/// the temp (`rename_no_replace`), which fails on an existing entry in the same
/// way, and refuses where that is unsupported too.
pub(crate) fn publish_backup_record(temp: &Path, final_path: &Path) -> std::io::Result<()> {
    std::fs::hard_link(temp, final_path)
}
