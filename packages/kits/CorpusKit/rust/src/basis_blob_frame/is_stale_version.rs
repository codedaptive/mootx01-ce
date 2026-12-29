// is_stale_version.rs: `is_stale_version`, same magic under another format version.

use super::{format_version, magic};

/// True when `persisted` carries the SAME magic as `current` but a DIFFERENT
/// format version: a blob written by another codec generation for this
/// provider. A blob too short to frame, or one whose magic differs (a keying
/// error, not a version skew), is not "stale" — the decoder reports those as
/// the corruption they are.
pub fn is_stale_version(persisted: &[u8], current: &[u8]) -> bool {
    match (magic(persisted), magic(current), format_version(persisted), format_version(current)) {
        (Some(pm), Some(cm), Some(pv), Some(cv)) => pm == cm && pv != cv,
        _ => false,
    }
}
