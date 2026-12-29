//! The sibling test of the `Empty` estate state.

use std::path::Path;

/// SQLite reads `<path>-wal` or `<path>-journal` when it opens `<path>`,
/// and may replay or discard what is there, so a zero-length estate with a
/// sibling holding data is not a new database. Each sibling is checked by
/// `lstat` and must be absent, or a regular file of length zero. On unix it
/// must also hold exactly one hard link (R-55): a second name for the inode
/// could reach bytes SQLite would replay. A link, a directory, any other
/// entry, or an `lstat` failure other than "not found" fails the test. Windows
/// `std` has no stable link count, so there the test is regular and zero-length
/// only.
pub(crate) fn siblings_hold_nothing(path: &Path) -> bool {
    ["-wal", "-journal"].iter().all(|suffix| {
        let mut sibling = path.as_os_str().to_os_string();
        sibling.push(suffix);
        match std::fs::symlink_metadata(&sibling) {
            Ok(m) => {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::MetadataExt as _;
                    m.file_type().is_file() && m.len() == 0 && m.nlink() == 1
                }
                #[cfg(not(unix))]
                {
                    m.file_type().is_file() && m.len() == 0
                }
            }
            Err(e) => e.kind() == std::io::ErrorKind::NotFound,
        }
    })
}
