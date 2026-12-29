// query_precision/word_tokens.rs
//
// The `word_tokens` function.

/// Lowercased word tokens of `s`: maximal runs of alphanumerics, case-folded.
/// Punctuation and whitespace are separators.
pub fn word_tokens(s: &str) -> Vec<String> {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(String::from)
        .collect()
}
