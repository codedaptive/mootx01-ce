//! `split_frontmatter`: a raw file split into its flat frontmatter map and its body.

use super::decode_yaml_double_quoted;
use std::collections::HashMap;

// MARK: - Parsing helpers

/// Split a raw file into (frontmatter map, body). When the file opens with a
/// `---` fence, everything up to the next `---` line is parsed as flat
/// `key: value`; the body is everything after. With no opening fence the
/// whole file is the body and the map is empty.
pub fn split_frontmatter(raw: &str) -> (HashMap<String, String>, String) {
    if !raw.starts_with("---\n") && !raw.starts_with("---\r\n") {
        return (HashMap::new(), raw.to_owned());
    }
    let lines: Vec<&str> = raw.split('\n').collect();
    // lines[0] is the opening "---". Find the closing fence.
    let mut closing_index: Option<usize> = None;
    for (i, line) in lines.iter().enumerate().skip(1) {
        let trimmed = line.trim_end_matches('\r');
        if trimmed == "---" {
            closing_index = Some(i);
            break;
        }
    }
    let close = match closing_index {
        Some(i) => i,
        // Unterminated fence — treat the whole file as body.
        None => return (HashMap::new(), raw.to_owned()),
    };

    let mut map: HashMap<String, String> = HashMap::new();
    for line in &lines[1..close] {
        let line = line.trim_end_matches('\r');
        if let Some(colon_pos) = line.find(':') {
            let key = line[..colon_pos].trim().to_owned();
            let raw_value = line[colon_pos + 1..].trim().to_owned();
            if !key.is_empty() {
                // Decode double-quoted YAML scalars produced by yaml_scalar_quote.
                // A value wrapped in `"…"` has its outer quotes stripped and its
                // escape sequences decoded so values round-trip verbatim through
                // export→import. Non-quoted values pass through unchanged.
                map.insert(key, decode_yaml_double_quoted(&raw_value));
            }
        }
    }

    let body = lines[close + 1..].join("\n");
    (map, body)
}
