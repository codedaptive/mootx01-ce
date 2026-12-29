//! Reads a whole regular file without reading through a link.

#[cfg(unix)]
use crate::open_flags;
use std::path::Path;

/// Read the whole regular file at `path` without reading through a link.
///
/// On unix the open carries `O_NOFOLLOW`, so a link at the last path component
/// is refused by the kernel (ELOOP) rather than followed.
/// It also carries `O_NONBLOCK`, so a FIFO swapped in at the path fails at the
/// check below instead of blocking the open until a writer appears. After the
/// open, the opened file (fstat) must be a regular file and the one the path
/// names now (lstat), same device and inode; anything else fails the read with
/// a fixed text. Six callers map failures to their own results:
/// `load_install_key` classifies the key file as unusable, returning backup
/// bytes in memory or `InstallKeyUnrecoverable`; `read_install_key` and
/// `repair_install_key_seamed` return `InstallKeyUnavailable` with an
/// unreadable-key-file detail; `read_backup_record` returns
/// `BackupRecord::Unusable` with a record-unreadable detail;
/// `manifest_records_encrypted` returns `InstallKeyUnavailable` with a
/// manifest-read detail; and `load_or_create_install_key` (`harness-keyfile`)
/// returns `InstallKeyUnavailable` with a "read: " detail.
///
/// At most `limit` bytes are read; `u64::MAX` reads the whole file.
///
/// Windows has no equivalent flag here; there only the open is made.
pub(crate) fn read_no_follow(path: &Path, limit: u64) -> std::io::Result<Vec<u8>> {
    use std::io::Read as _;
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.custom_flags(open_flags::O_NOFOLLOW | open_flags::O_NONBLOCK);
    }
    let file = options.open(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        let opened = file.metadata()?;
        let named = std::fs::symlink_metadata(path)?;
        if !opened.file_type().is_file()
            || !named.file_type().is_file()
            || opened.dev() != named.dev()
            || opened.ino() != named.ino()
        {
            return Err(std::io::Error::new(
                std::io::ErrorKind::Other,
                "the entry changed while it was opened; links are not followed",
            ));
        }
    }
    let mut bytes = Vec::new();
    file.take(limit).read_to_end(&mut bytes)?;
    Ok(bytes)
}
