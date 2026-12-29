//! Python-semantics text helpers for the hand-written scanners.
//!
//! Each function mirrors a Python string or `re` built-in on `&[char]`
//! (Unicode scalar values, equal to Python code points for valid UTF-8).
//! Divergences from Python are noted inline.

mod is_python_whitespace;
mod py_lstrip;
mod py_rstrip;
mod py_strip;
mod py_split;
mod py_lower_char;
mod py_lower;
mod py_word_char;
mod py_digit;
mod py_ascii_alnum;
mod py_ascii_alpha;
mod py_ascii_upper;
mod word_boundary_at;
mod word_start_boundary;
mod word_end_boundary;
mod cp_to_utf8_offset;
mod py_casefold;
mod py_ignorecase_eq;
mod py_splitlines;

// G-16 parity unit tests for the crate-private case helpers.

#[cfg(test)]
mod g16_tests;

pub use is_python_whitespace::is_python_whitespace;
pub use py_lstrip::py_lstrip;
pub use py_rstrip::py_rstrip;
pub use py_strip::py_strip;
pub use py_split::py_split;
pub use py_lower_char::py_lower_char;
pub use py_lower::py_lower;
pub use py_word_char::py_word_char;
pub use py_digit::py_digit;
pub use py_ascii_alnum::py_ascii_alnum;
pub use py_ascii_alpha::py_ascii_alpha;
pub use py_ascii_upper::py_ascii_upper;
pub use word_boundary_at::word_boundary_at;
pub use word_start_boundary::word_start_boundary;
pub use word_end_boundary::word_end_boundary;
pub use cp_to_utf8_offset::cp_to_utf8_offset;
pub(crate) use py_casefold::py_casefold;
pub(crate) use py_ignorecase_eq::py_ignorecase_eq;
pub(crate) use py_splitlines::py_splitlines;
