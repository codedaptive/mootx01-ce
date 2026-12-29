//! How the backup record's file write failed.

/// How `write_backup_record_file_seamed` failed. `write_backup_record_seamed`
/// maps each case to the caller's error.
#[derive(Debug)]
pub enum BackupFileError {
    /// An entry of any kind is at the record name, found by the link or by the
    /// no-replace rename; it was neither replaced nor followed and stays as
    /// found. Also every attempt at a free temp name finding its name taken
    /// (`create_backup_temp_seamed`), as the Swift port reports it.
    Exists,
    /// Unix only: off unix the no-replace rename is never reached. The folder can
    /// hold neither a hard link nor a no-replace rename: the link
    /// failed with an errno `link_unsupported` accepts and the rename with one
    /// `rename_unsupported` accepts. Carries the rename's error. Nothing was
    /// written at the record name.
    #[cfg(unix)]
    NoAtomicPublish(std::io::Error),
    /// Any other failure: the temp could not be made or staged (a close(2)
    /// error included), the link or the rename failed for another reason, or,
    /// with the record already published, the temp's unlink or the folder's
    /// fsync failed.
    Io(std::io::Error),
}
