use std::path::Path;

/// Size of a file on disk, or 0 when the metadata cannot be read.
///
/// A file whose size is unreadable is charged as 0 rather than rejected:
/// the read that follows will fail on its own terms with a filesystem
/// error, and inventing a limit breach for a stat failure would report
/// the wrong cause.
pub(crate) fn file_byte_count(path: &Path) -> usize {
    std::fs::metadata(path).map(|m| m.len() as usize).unwrap_or(0)
}
