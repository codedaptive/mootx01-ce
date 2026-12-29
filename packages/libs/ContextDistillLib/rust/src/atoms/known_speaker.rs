//! `known_speaker`: the known speaker tag of a line.

use crate::shape::{scan_tag_line_with_body, KNOWN_SPEAKERS};

/// Try to parse a speaker-label line (Python `_known_speaker`).
///
/// Returns `(speaker, body_cp_offset)` where `body_cp_offset` is the
/// code-point index of the body start within `line`.
pub fn known_speaker(line: &str) -> Option<(String, usize)> {
    let (tag, body_cp) = scan_tag_line_with_body(line)?;
    // Check KNOWN_SPEAKERS or "speaker " prefix.
    let valid = KNOWN_SPEAKERS.contains(&tag.as_str())
        || tag.starts_with("speaker ");
    if !valid {
        return None;
    }
    Some((tag, body_cp))
}
