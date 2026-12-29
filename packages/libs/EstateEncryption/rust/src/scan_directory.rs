//! The directory the R-78 scan lists for a key directory.

use std::path::Path;

/// The directory the R-78 scan lists for the key directory `directory`. The
/// empty path is the current directory, as `.` is (AMBER 3): `read_dir("")`
/// fails with ENOENT, which the scan reads as "holds nothing".
pub(crate) fn scan_directory(directory: &Path) -> &Path {
    if directory.as_os_str().is_empty() {
        Path::new(".")
    } else {
        directory
    }
}
