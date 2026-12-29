//! `py_strip`: Python `str.strip()` over a char slice.

use super::py_lstrip::py_lstrip;
use super::py_rstrip::py_rstrip;

/// Return the sub-slice with leading and trailing whitespace removed.
/// Mirrors Python `str.strip()` (no argument → strips whitespace).
pub fn py_strip(chars: &[char]) -> &[char] {
    py_rstrip(py_lstrip(chars))
}
