// token_compaction/lowercase_core.rs
//
// `lowercase_core`: The token's word core: leading/trailing ASCII punctuation stripped, ASCII letters
// lowercased (ASCII-only fold).

use super::is_strippable_punct::is_strippable_punct;

/// The token's word core: leading/trailing ASCII punctuation stripped,
/// ASCII letters lowercased (ASCII-only fold).
pub(super) fn lowercase_core(token: &str) -> String {
    let chars: Vec<char> = token.chars().collect();
    let mut start = 0;
    let mut end = chars.len();
    while start < end && is_strippable_punct(chars[start]) {
        start += 1;
    }
    while end > start && is_strippable_punct(chars[end - 1]) {
        end -= 1;
    }
    chars[start..end]
        .iter()
        .map(|c| {
            if c.is_ascii_uppercase() {
                c.to_ascii_lowercase()
            } else {
                *c
            }
        })
        .collect()
}
