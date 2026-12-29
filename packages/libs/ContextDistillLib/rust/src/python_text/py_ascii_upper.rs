//! `py_ascii_upper`: the explicit `[A-Z]` class.

/// True if `c` is an uppercase ASCII letter `[A-Z]`.
#[inline]
pub fn py_ascii_upper(c: char) -> bool {
    c.is_ascii_uppercase()
}
