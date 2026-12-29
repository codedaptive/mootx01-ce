//! `scan_tag_line`: the tag of a tag line.

use super::scan_tag_line_with_body::scan_tag_line_with_body;

/// Try to match a tag-line at the start of `line`.
///
/// Mirrors Python's TAG_LINE regex:
///   `^\s*([A-Za-z][A-Za-z0-9_ -]{0,23}):\s*(.*)$`
///
/// Returns `Some(tag_lowercase)` where `tag_lowercase` is
/// `match.group(1).strip().lower()`, i.e., the tag name stripped of
/// trailing whitespace and lowercased. Returns `None` if the line does
/// not match.
///
/// Uses the full tag matcher so shape and speaker parsing share the same
/// Unicode whitespace and Python `(.*)$` semantics.
pub(crate) fn scan_tag_line(line: &str) -> Option<String> {
    scan_tag_line_with_body(line).map(|(tag, _)| tag)
}
