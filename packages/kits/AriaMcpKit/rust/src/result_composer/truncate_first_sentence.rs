//! `truncate_first_sentence`, the capped first sentence of a value.

use super::normalize_value;
use unicode_segmentation::UnicodeSegmentation;

/// The first sentence of a value, in four steps:
///   1. normalize it (`normalize_value`);
///   2. keep the prefix through the first `.`, `!` or `?` that is followed by
///      a space or ends the value, scanning Unicode scalars (not graphemes);
///      with no such terminator, keep the whole value;
///   3. cap at 120 grapheme clusters, with no ellipsis;
///   4. if the last scalar is now a space (U+0020), drop it.
///
/// Step 4 keeps the value trimmed as rule 1 requires, so applying the function
/// to its own output gives the same text (drawer hydration applies it, then
/// the renderers apply it again).
pub fn truncate_first_sentence(raw: &str) -> String {
    let normalized = normalize_value(raw);
    let mut capped: String = first_sentence(&normalized).graphemes(true).take(120).collect();
    if capped.ends_with(' ') {
        capped.pop();
    }
    capped
}

/// Prefix of `text` through its first sentence terminator (step 2 above).
fn first_sentence(text: &str) -> &str {
    let mut chars = text.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if matches!(ch, '.' | '!' | '?') && matches!(chars.peek(), None | Some((_, ' '))) {
            return &text[..index + ch.len_utf8()];
        }
    }
    text
}
