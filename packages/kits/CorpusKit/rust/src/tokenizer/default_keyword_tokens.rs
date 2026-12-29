// default_keyword_tokens.rs: `default_keyword_tokens`, the default keyword tokenization.

use super::scan_keyword_tokens;

/// Default keyword tokenization: lowercase and split on Unicode-alphabetic /
/// ASCII-digit boundaries. The contextual Greek final-sigma form is folded to
/// U+03C3 so the canonical token bytes do not depend on the platform Unicode
/// engine.
pub fn default_keyword_tokens(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    scan_keyword_tokens(text, |_, token| out.push(token));
    out
}
