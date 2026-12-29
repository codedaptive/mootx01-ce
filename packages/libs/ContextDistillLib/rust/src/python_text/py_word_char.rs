//! `py_word_char`: Python regex `\w`, over the frozen word table.

// Private ranges generated from the oracle rather than toolchain Unicode data
// (src/python_regex_classes.rs, written by Oracle/gen_g16_vectors.py).
include!("../python_regex_classes.rs");

/// True for Python regex `\w`: L*, Nd, Nl, No, or underscore.
///
/// Membership is frozen at Unicode 17.0.0 from the Python oracle, independent
/// of the Rust toolchain's Unicode data. The Alphabetic derived property is
/// not the word class: Other_Alphabetic marks and circled letters are excluded.
#[inline]
pub fn py_word_char(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_alphanumeric() || c == '_';
    }
    let cp = c as u32;
    let index = PYTHON_WORD_RANGES.partition_point(|&(_, end)| end < cp);
    PYTHON_WORD_RANGES
        .get(index)
        .is_some_and(|&(start, _)| start <= cp)
}
