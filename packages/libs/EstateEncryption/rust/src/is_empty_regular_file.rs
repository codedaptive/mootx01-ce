//! The file test of the `Empty` estate state.

/// `Empty`'s file test (R-38, R-46, R-55). `lstat` on the path and `fstat` on
/// the opened file both say a regular file of length zero. On unix the two
/// records must also name the same file (device and inode), and each must show
/// exactly one hard link: a second name for the inode could reach a key written
/// into it. That guarantees the opened file is the inode `lstat` saw. It does
/// not guarantee the path still names that inode at `open`: the file can be
/// renamed aside and a link to it placed at the path, with the aside name then
/// removed, between the two calls, and the test still holds. That window is the
/// link-race residual in SPEC § 12. Both records are checked because a link
/// added between `lstat` and `fstat` shows only on the `fstat` record (the device
/// and inode match ties the two to one inode), so neither link-count check is
/// redundant. Windows `std` exposes no stable file identity or link count
/// (`number_of_links` is unstable), so those checks are unix only and Windows
/// relies on the regular-file and zero-length tests alone.
pub(crate) fn is_empty_regular_file(at_path: &std::fs::Metadata, opened: &std::fs::Metadata) -> bool {
    let regular_and_zero = at_path.file_type().is_file()
        && at_path.len() == 0
        && opened.is_file()
        && opened.len() == 0;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        regular_and_zero
            && at_path.dev() == opened.dev()
            && at_path.ino() == opened.ino()
            && at_path.nlink() == 1
            && opened.nlink() == 1
    }
    #[cfg(not(unix))]
    {
        regular_and_zero
    }
}
