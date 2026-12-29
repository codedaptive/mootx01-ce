//! A packed 64-bit HLC column value back to its fields.

use super::*;

/// Reconstruct an HLC from its packed integer. Uses the canonical
/// inverse HLC::from_packed, which matches HLC::packed's layout
/// (node<<56 | logical<<40 | physical).
pub(super) fn unpack_hlc(packed: u64) -> HLC {
    HLC::from_packed(packed)
}
