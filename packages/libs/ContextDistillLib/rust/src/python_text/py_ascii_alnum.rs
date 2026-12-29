//! `py_ascii_alnum`: the explicit `[A-Za-z0-9]` class.

/// True if `c` is a Python `[A-Za-z0-9]` ASCII alphanumeric character.
///
/// Unlike `py_word_char`, this mirrors explicit `[A-Za-z0-9]` char
/// classes in patterns like WORD_RE that exclude Unicode-only alnum.
#[inline]
pub fn py_ascii_alnum(c: char) -> bool {
    c.is_ascii_alphanumeric()
}
