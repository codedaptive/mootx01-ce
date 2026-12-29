// reduction_signals/reference_codes.rs
//
// The `reference_codes` function.

use std::collections::BTreeSet;

/// Extract reference codes of the form `REF-NNNN` (case-insensitive `ref`
/// prefix, a hyphen, then digits) from `content`. The split-fact join key.
/// Pure and deterministic; uses Unicode `char::is_alphanumeric` and
/// `char::is_numeric` (not ASCII-restricted).
pub fn reference_codes(content: &str) -> BTreeSet<String> {
    let mut codes = BTreeSet::new();
    if content.is_empty() {
        return codes;
    }
    let lower = content.to_lowercase();
    // Token scan: split on non-alphanumeric-and-non-hyphen, keep ref-<digits>.
    for token in lower.split(|c: char| !c.is_alphanumeric() && c != '-') {
        if let Some(suffix) = token.strip_prefix("ref-") {
            if !suffix.is_empty() && suffix.chars().all(|c| c.is_numeric()) {
                codes.insert(token.to_string());
            }
        }
    }
    codes
}
