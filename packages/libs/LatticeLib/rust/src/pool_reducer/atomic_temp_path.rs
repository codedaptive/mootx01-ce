// pool_reducer/atomic_temp_path.rs — atomic_temp_path, the hidden temporary sibling of a destination.

use std::io;
use std::path::{Path, PathBuf};

/// Builds a hidden temporary sibling without requiring a UTF-8 destination name.
pub(super) fn atomic_temp_path(dest: &Path, pid: u32, n: u64) -> io::Result<PathBuf> {
    let parent = dest.parent().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "destination path has no parent")
    })?;
    let file_name = dest.file_name().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "destination path has no file name")
    })?;
    let mut temp_name = std::ffi::OsString::from(".");
    temp_name.push(file_name);
    temp_name.push(format!(".tmp-{pid}-{n}"));
    Ok(parent.join(temp_name))
}
