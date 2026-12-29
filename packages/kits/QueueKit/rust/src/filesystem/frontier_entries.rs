use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::error::QueueError;

pub(super) fn frontier_entries(dir: &Path, probe: &str) -> Result<Vec<String>, QueueError> {
    let unavailable = |e: std::io::Error| {
        QueueError::BackendUnavailable(format!(
            "{probe} list {}/: {e}",
            dir.file_name().unwrap_or_default().to_string_lossy()
        ))
    };
    let listing = match fs::read_dir(dir) {
        Ok(listing) => listing,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(unavailable(e)),
    };
    listing
        .map(|entry| entry.map(|e| e.file_name().to_string_lossy().into_owned()).map_err(unavailable))
        .collect()
}
