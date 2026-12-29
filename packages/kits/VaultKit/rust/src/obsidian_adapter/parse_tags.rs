//! `parse_tags`: the inline `#tag` tokens of a body.

/// Extract inline `#tag` tokens from a body, excluding the `# heading` form
/// (a `#` followed by whitespace). A tag starts with a letter and continues
/// with word characters, `-`, `_`, or `/`. The `#` must not be preceded by a
/// word character (so `C#` is not a tag).
pub(crate) fn parse_tags(body: &str) -> Vec<String> {
    let mut tags: Vec<String> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let chars: Vec<char> = body.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '#' {
            // The `#` must not be preceded by a word character.
            let preceded_by_word = i > 0
                && {
                    let prev = chars[i - 1];
                    prev.is_alphanumeric() || prev == '_'
                };
            if !preceded_by_word && i + 1 < chars.len() {
                let next = chars[i + 1];
                // Must start with a letter (not whitespace, not `#`).
                if next.is_alphabetic() {
                    // Consume the tag: letters, digits, `-`, `_`, `/`.
                    let start = i + 1;
                    let mut end = start;
                    while end < chars.len() {
                        let c = chars[end];
                        if c.is_alphanumeric() || c == '-' || c == '_' || c == '/' {
                            end += 1;
                        } else {
                            break;
                        }
                    }
                    let tag: String = chars[start..end].iter().collect();
                    if seen.insert(tag.clone()) {
                        tags.push(tag);
                    }
                    i = end;
                    continue;
                }
            }
        }
        i += 1;
    }
    tags
}
