//! `word_boundary_at`: Python `\b` at a position.

use super::py_word_char::py_word_char;

/// Return true if a Python `\b` word boundary exists at `pos` in `chars`.
///
/// Boundary means `is_word(chars[pos-1]) != is_word(chars[pos])`, with out-of-range
/// positions treated as non-word. `\w` is `py_word_char` (Python's frozen `\w`
/// class: L*, Nd, Nl, No and `_`).
#[inline]
pub fn word_boundary_at(chars: &[char], pos: usize) -> bool {
    let before = if pos > 0 { py_word_char(chars[pos - 1]) } else { false };
    let after = if pos < chars.len() { py_word_char(chars[pos]) } else { false };
    before != after
}
