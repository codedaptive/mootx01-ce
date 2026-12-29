//! Split of record content on whitespace-pipe-whitespace.

use crate::python_text::is_python_whitespace;

/// Split `content` on `\s+\|\s+` (whitespace-pipe-whitespace) and return
/// all non-empty (after strip) parts.
///
/// Mirrors Python:
///   `[part for part in re.split(r"\s+\|\s+", content) if part.strip()]`
///
/// If no delimiter is found, the entire content is the single part. This
/// means `pipe_parts >= 1` for all non-empty content — matching the oracle
/// observation that all 509 rows have `pipe_parts >= 1`.
pub(super) fn split_pipe_parts(content: &str) -> Vec<&str> {
    // Collect (byte_offset, char) pairs for delimiter scanning.
    let indexed: Vec<(usize, char)> = content.char_indices().collect();
    let n = indexed.len();
    let mut result: Vec<&str> = Vec::new();
    let mut part_start_byte: usize = 0;
    let mut i = 0;

    while i < n {
        // Check for delimiter start: requires at least one whitespace
        if is_python_whitespace(indexed[i].1) {
            let delim_start_byte = indexed[i].0;
            let mut j = i;
            // Consume \s+
            while j < n && is_python_whitespace(indexed[j].1) {
                j += 1;
            }
            // Need '|'
            if j < n && indexed[j].1 == '|' {
                let after_pipe = j + 1;
                // Need at least one \s after '|'
                if after_pipe < n && is_python_whitespace(indexed[after_pipe].1) {
                    let mut k = after_pipe;
                    while k < n && is_python_whitespace(indexed[k].1) {
                        k += 1;
                    }
                    // Delimiter found: indexed[i..j] is \s+, indexed[j] is |,
                    // indexed[after_pipe..k] is \s+. The next part starts at k.
                    let part = &content[part_start_byte..delim_start_byte];
                    result.push(part);
                    part_start_byte = if k < n { indexed[k].0 } else { content.len() };
                    i = k;
                    continue;
                }
            }
        }
        i += 1;
    }
    // Last (or only) part
    result.push(&content[part_start_byte..]);

    // Filter: keep only parts that are non-empty after strip
    result
        .into_iter()
        .filter(|p| !p.trim_matches(is_python_whitespace).is_empty())
        .collect()
}
