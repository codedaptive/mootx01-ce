// write_atomically: write through a temporary file and rename into place.

use std::fs;
use std::io;
use std::path::Path;

/// Write through a sibling temporary file and rename it into place, so a
/// reader never sees a torn file.
pub(super) fn write_atomically(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let file_name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let temporary = path.with_file_name(format!(".{file_name}.{}.tmp", std::process::id()));
    fs::write(&temporary, bytes)?;
    fs::rename(&temporary, path)
}
