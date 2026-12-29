// config_json/has_duplicate_keys.rs — the repeated-key half of the readability rule.

use std::collections::BTreeSet;

/// Whether some object in the JSON text names a key twice (after unescaping,
/// compared as bytes). serde_json keeps a repeated key's last value and Foundation
/// its first, so the readers refuse such a file. A key the scan cannot decode also
/// answers true: it is refused rather than passed, since its repeats cannot be
/// compared. Meant for text that also parses as JSON. Swift twin:
/// `ConfigJSONText.hasDuplicate`.
pub(crate) fn has_duplicate_keys(bytes: &[u8]) -> bool {
    // Per open container: None for an array, else the object's keys so far.
    let mut stack: Vec<Option<BTreeSet<String>>> = Vec::new();
    let mut expecting_key = false;
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'{' => {
                stack.push(Some(BTreeSet::new()));
                expecting_key = true;
            }
            b'[' => {
                stack.push(None);
                expecting_key = false;
            }
            b'}' | b']' => {
                stack.pop();
                expecting_key = false;
            }
            b',' => expecting_key = matches!(stack.last(), Some(Some(_))),
            b':' => expecting_key = false,
            b'"' => {
                let start = index;
                index += 1;
                // Now past the opening quote; scan to the closing quote, and a backslash
                // escapes the next byte.
                while index < bytes.len() && bytes[index] != b'"' {
                    index += if bytes[index] == b'\\' { 2 } else { 1 };
                }
                if expecting_key && index < bytes.len() {
                    if let Some(Some(keys)) = stack.last_mut() {
                        // A key that does not decode is a refusal, never "no repeat": a reader must not
                        // pass text whose keys it cannot compare. Swift: the same rule.
                        let Ok(key) = serde_json::from_slice::<String>(&bytes[start..=index]) else { return true };
                        if !keys.insert(key) {
                            return true;
                        }
                    }
                }
            }
            _ => {}
        }
        index += 1;
    }
    false
}
