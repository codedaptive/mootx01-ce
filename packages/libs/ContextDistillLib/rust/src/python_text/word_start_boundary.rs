//! `word_start_boundary`: `\b` before a match start.

use super::word_boundary_at::word_boundary_at;

/// Return true if a `\b` word boundary exists BEFORE `pos` (i.e. pos
/// is the START of a potential word match).
///
/// Equivalent to `word_boundary_at(chars, pos)` when the char at `pos`
/// is a word char (which is the usual case for word-start positions).
#[inline]
pub fn word_start_boundary(chars: &[char], pos: usize) -> bool {
    word_boundary_at(chars, pos)
}
