//! `estimate_tokens`: the deterministic advisory token-count estimator.

use crate::python_text::py_split;

/// Deterministic advisory token-count estimator.
///
/// Formula: `(3 * bytes + 16 * words + 12) / 24`, where `words` is the
/// whitespace-delimited token count (Python `text.split()`). Operands are
/// non-negative, so Rust integer division matches Python `//`.
pub fn estimate_tokens(text: &str) -> u64 {
    // Count whitespace-delimited tokens (mirrors Python str.split()).
    let chars: Vec<char> = text.chars().collect();
    let word_count = py_split(&chars).len() as u64;
    if word_count == 0 {
        return 0;
    }
    let byte_len = text.len() as u64; // str::len() returns UTF-8 byte count
    // Formula: (3 * bytes + 16 * words + 12) // 24
    (3 * byte_len + 16 * word_count + 12) / 24
}
