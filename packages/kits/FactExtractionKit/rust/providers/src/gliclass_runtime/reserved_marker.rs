//! The first reserved marker a text holds.
use super::RESERVED_MARKERS;

/// The first reserved marker `text` holds (byte comparison, so a combining
/// mark after a marker does not hide it).
pub fn reserved_marker(text: &str) -> Option<&'static str> {
    RESERVED_MARKERS.iter().copied().find(|marker| text.contains(marker))
}
