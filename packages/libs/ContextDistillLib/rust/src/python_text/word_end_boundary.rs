//! `word_end_boundary`: `\b` after a match end.

use super::word_boundary_at::word_boundary_at;

/// Return true if a `\b` word boundary exists AFTER the matched region
/// ending at `end` (exclusive).
///
/// This is `word_boundary_at(chars, end)`.
#[inline]
pub fn word_end_boundary(chars: &[char], end: usize) -> bool {
    word_boundary_at(chars, end)
}
