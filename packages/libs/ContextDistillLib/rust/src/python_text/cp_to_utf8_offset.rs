//! `cp_to_utf8_offset`: code-point index to UTF-8 byte offset.

/// Compute the UTF-8 byte offset corresponding to code-point index
/// `cp_idx` in `chars`.
///
/// Python code-point indices (used throughout this codebase) are
/// equivalent to indices into `chars` (a `Vec<char>`).  This function
/// converts such an index to the byte offset in the original UTF-8
/// `&str`, which is needed for the `span_utf8_offset_unit` field in
/// oracle output.
///
/// `cp_idx` must be `<= chars.len()`.  If `cp_idx == chars.len()`,
/// returns the total byte length of the string.
pub fn cp_to_utf8_offset(chars: &[char], cp_idx: usize) -> usize {
    chars[..cp_idx].iter().map(|c| c.len_utf8()).sum()
}
