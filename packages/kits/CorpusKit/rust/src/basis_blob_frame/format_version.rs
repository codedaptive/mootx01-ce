// format_version.rs: `format_version`, a blob's format-version byte.

use super::LENGTH;

/// The format-version byte of `blob`, or `None` when the blob is too short
/// to carry a frame.
pub fn format_version(blob: &[u8]) -> Option<u8> {
    if blob.len() >= LENGTH {
        Some(blob[4])
    } else {
        None
    }
}
