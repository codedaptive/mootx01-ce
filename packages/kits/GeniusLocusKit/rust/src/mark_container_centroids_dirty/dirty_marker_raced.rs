//! The error text of a dirty-marker write that lost every attempt.

/// The error text when every attempt to mark the estate dirty lost its compare-and-swap to a
/// settle's `clean`.
pub(super) const DIRTY_MARKER_RACED: &str = "centroid dirty marker raced";
