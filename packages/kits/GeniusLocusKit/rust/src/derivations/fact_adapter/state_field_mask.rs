//! `STATE_FIELD_MASK`: the lifecycle state field of an adjective bitmap.

/// Bits 0-5 of an adjective bitmap: the lifecycle state field (cookbook
/// §2.3). The bits above it (sensitivity, exportability, trust and the flag
/// bits 24-27) are copied onto the staged facts.
pub(crate) const STATE_FIELD_MASK: i64 = 63;
