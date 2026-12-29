//! The envelope's open and close markers, shared by encode, encode_fields, decode and decode_fields.

/// The opening marker prefix (carries the version digits, then a newline).
pub(super) const OPEN_MARKER_PREFIX: &str = "<!-- MOOT-ENVELOPE v";
/// The closing marker.
pub(super) const CLOSE_MARKER: &str = "MOOT-ENVELOPE -->";
