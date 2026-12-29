// context_synthesizer/tokens.rs
//
// The `tokens` function.

/// Lowercase alphanumeric tokens. Locale-free; identical to Swift's
/// `tokens` over ASCII conformance vectors.
pub fn tokens(s: &str) -> Vec<String> {
    let lower = s.to_lowercase();
    lower
        .split(|c: char| !(c.is_alphabetic() || c.is_numeric()))
        .filter(|t| !t.is_empty())
        .map(String::from)
        .collect()
}
