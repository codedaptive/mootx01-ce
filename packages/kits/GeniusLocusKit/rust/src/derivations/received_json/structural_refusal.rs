//! `structural_refusal`: rules 1 to 5 in one pass over the bytes.

use super::container::{matches, value_kind, Container};
use super::json_tokens::{decoded_key, is_integer_literal, scan_string};
use super::position::{Kind, Position};

/// Rules 1 to 5 in one pass, or `None` when the bytes keep them. Strings are
/// scanned whole, so their contents never count as structure. Containers
/// nested deeper than `fact_extraction_kit::JSON_MAXIMUM_NESTING` (64) are
/// refused before any per-container work; serde_json
/// would refuse past 128 in any case. Malformed text that passes is
/// serde_json's to refuse. Linear in the byte count: each byte is read a
/// bounded number of times, and per-container and per-value work is bounded
/// by the document's position count.
pub(super) fn structural_refusal(bytes: &[u8], positions: &[Position]) -> Option<String> {
    let mut stack: Vec<Container> = Vec::new();
    // `expecting_value` is set after `:` in an object and after `[` or `,` in
    // an array: the next token is the value at the top container's current
    // key or index.
    let (mut expecting_key, mut expecting_value) = (false, false);
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'"' => {
                let Some(string) = scan_string(bytes, index) else { return Some("holds a bad escape".into()) };
                if expecting_key && stack.last().is_some_and(|top| top.is_object) {
                    if string.has_confusable { return Some("names a key holding U+212A, U+037E or U+1FEF".into()); }
                    let top = stack.last_mut().unwrap();
                    // A key's text matters only in a dictionary (the ASCII
                    // rule) or on the way to a position (the path).
                    if string.end < bytes.len() && (top.is_dictionary || !top.live.is_empty()) {
                        let Some(key) = decoded_key(&bytes[index..=string.end]) else { return Some("names a key it cannot decode".into()) };
                        if top.is_dictionary && !string.is_ascii { return Some("names a non-ASCII key in a dictionary".into()); }
                        top.key = key;
                    }
                } else if expecting_value {
                    expecting_value = false;
                    match value_kind(&stack, positions) {
                        Some(Kind::Identifier) if !string.is_ascii => return Some("holds a non-ASCII identifier".into()),
                        Some(Kind::Integer) => return Some("holds a string where an integer is declared".into()),
                        Some(Kind::Number) => return Some("holds a string where a number is declared".into()),
                        _ => {}
                    }
                }
                index = string.end;
            }
            open @ (b'{' | b'[') => {
                // `expecting_value` is reset below, for this container's own slots.
                if expecting_value
                    && matches!(value_kind(&stack, positions), Some(Kind::Identifier | Kind::Integer | Kind::Text | Kind::Number)) {
                    return Some("holds a container where an identifier, an integer, text or a number is declared".into());
                }
                let is_object = open == b'{';
                // This container's path has `depth` steps; its last step is
                // the parent's current key or index.
                let depth = stack.len();
                if depth >= fact_extraction_kit::JSON_MAXIMUM_NESTING { return Some(format!("nests deeper than {} levels", fact_extraction_kit::JSON_MAXIMUM_NESTING)); }
                let live: Vec<usize> = match stack.last() {
                    Some(parent) => parent.live.iter().copied().filter(|&p| matches(&positions[p].steps[depth - 1], parent)).collect(),
                    None => (0..positions.len()).collect(),
                };
                let is_dictionary = is_object
                    && live.iter().any(|&p| positions[p].kind == Kind::Dictionary && positions[p].steps.len() == depth);
                let live = live.into_iter().filter(|&p| positions[p].steps.len() > depth).collect();
                stack.push(Container { is_object, is_dictionary, live, key: String::new(), index: 0 });
                expecting_key = is_object;
                expecting_value = !is_object;
            }
            b'}' | b']' => { stack.pop(); expecting_key = false; expecting_value = false; }
            b',' => {
                if let Some(top) = stack.last_mut() {
                    if top.is_object { expecting_key = true } else { top.index += 1; expecting_value = true; }
                }
            }
            b':' => { expecting_key = false; expecting_value = stack.last().is_some_and(|top| top.is_object); }
            b' ' | b'\t' | b'\n' | b'\r' => {}
            // A literal or a number starts here, or continues.
            _ => {
                if expecting_value {
                    expecting_value = false;
                    match value_kind(&stack, positions) {
                        Some(Kind::Identifier) => return Some("holds a non-string where an identifier is declared".into()),
                        Some(Kind::Integer) if !is_integer_literal(bytes, index) =>
                            return Some("holds a non-integer where an integer is declared".into()),
                        // `true`, `false` and `null` start with a letter; a
                        // number starts with a minus or a digit (its grammar is
                        // serde_json's to check).
                        Some(Kind::Text) => return Some("holds a non-string where text is declared".into()),
                        Some(Kind::Number) if !(bytes[index] == b'-' || bytes[index].is_ascii_digit()) =>
                            return Some("holds a non-number where a number is declared".into()),
                        _ => {}
                    }
                }
                expecting_key = false;
            }
        }
        index += 1;
    }
    None
}
