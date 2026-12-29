//! `py_ascii_alpha`: the explicit `[A-Za-z]` class.

/// True if `c` is an ASCII letter `[A-Za-z]`.
#[inline]
pub fn py_ascii_alpha(c: char) -> bool {
    c.is_ascii_alphabetic()
}
