// token_compaction/trailing_punctuation.rs
//
// `trailing_punctuation`: The token's trailing run of clause punctuation (".,;:!?").

use super::is_clause_punct::is_clause_punct;

/// The token's trailing run of clause punctuation (".,;:!?").
pub(super) fn trailing_punctuation(token: &str) -> String {
    let chars: Vec<char> = token.chars().collect();
    let mut idx = chars.len();
    while idx > 0 && is_clause_punct(chars[idx - 1]) {
        idx -= 1;
    }
    chars[idx..].iter().collect()
}
