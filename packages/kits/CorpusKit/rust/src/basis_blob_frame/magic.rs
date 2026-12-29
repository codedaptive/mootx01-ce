// magic.rs: `magic`, a blob's four magic bytes.

use super::LENGTH;

/// The 4 magic bytes of `blob`, or `None` when the blob is too short.
pub fn magic(blob: &[u8]) -> Option<&[u8]> {
    if blob.len() >= LENGTH {
        Some(&blob[..4])
    } else {
        None
    }
}
