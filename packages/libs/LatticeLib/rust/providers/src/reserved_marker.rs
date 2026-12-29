use crate::reserved_markers::RESERVED_MARKERS;

/// The first of `RESERVED_MARKERS`, in list order, that `text` holds (byte
/// comparison, so a combining mark after a marker does not hide it).
pub fn reserved_marker(text: &str) -> Option<&'static str> {
    RESERVED_MARKERS.iter().copied().find(|marker| text.contains(marker))
}
