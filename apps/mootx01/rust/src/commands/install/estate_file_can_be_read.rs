use std::path::Path;

/// Whether the estate file's header can be read, as far as a probe that never
/// opens the file can tell. The posture decision stays with the classifier
/// (`detect_estate_file_state`); this only chooses the wording of a ciphertext
/// result, so a path that cannot be read is not reported as an encrypted estate.
///
/// The probe does not open the file, so a FIFO at the path, or behind a link,
/// cannot block it. `access` and `metadata` both follow links: a dangling link
/// fails, and so does a file without read permission or a parent directory
/// without search permission. Only a readable regular file counts as readable,
/// so a link to a directory, FIFO, socket or device does not.
#[cfg(unix)]
pub(crate) fn estate_file_can_be_read(path: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Ok(c_path) = std::ffi::CString::new(path.as_os_str().as_bytes()) else {
        return false;
    };
    // SAFETY: `c_path` is a NUL-terminated string that lives across the call, and
    // `access` reads it without retaining the pointer.
    if unsafe { libc::access(c_path.as_ptr(), libc::R_OK) } != 0 {
        return false;
    }
    std::fs::metadata(path).map(|m| m.is_file()).unwrap_or(false)
}

#[cfg(not(unix))]
pub(crate) fn estate_file_can_be_read(path: &Path) -> bool {
    std::fs::metadata(path).map(|m| m.is_file()).unwrap_or(false)
}
