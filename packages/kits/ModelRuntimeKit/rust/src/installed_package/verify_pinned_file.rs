use std::path::Path;
use super::{PinnedFile, streamed_sha256};

/// One file against its pin: its size first (an oversized file is never read),
/// then its sha256, streamed and read no further than the pin.
pub fn verify_pinned_file(file: &PinnedFile, path: &Path) -> Result<(), String> {
    let metadata = std::fs::symlink_metadata(path).map_err(|_| format!("{} is not a regular file", file.path))?;
    if !metadata.is_file() { return Err(format!("{} is not a regular file", file.path)); }
    let size = i64::try_from(metadata.len()).map_err(|_| format!("{} is too large", file.path))?;
    if size != file.bytes {
        return Err(format!("{} is {size} bytes; the manifest pins {}", file.path, file.bytes));
    }
    if streamed_sha256(path, file.bytes).map_err(|reason| format!("{}: {reason}", file.path))? != file.sha256 {
        return Err(format!("{} does not match its pinned sha256", file.path));
    }
    Ok(())
}
