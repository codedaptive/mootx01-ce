//! `heading_level`: the heading level of a line.

use crate::scanners::{scan_bold_heading_re, scan_markdown_heading_re};
use crate::shape::scan_heading_lead;

/// Return the heading level of `line` (1–7), or `None` if not a heading.
///
/// Mirrors Python `_heading_level(line)`:
/// - Markdown `#` headings: level = number of `#` characters (1–6).
/// - Bold headings `**...**`: level 7.
/// - HEADING_LEAD keyword lines: level 1.
pub fn heading_level(line: &str) -> Option<usize> {
    // Try MARKDOWN_HEADING_RE first (Python order matches left-to-right).
    let md_matches = scan_markdown_heading_re(line);
    if let Some(m) = md_matches.first() {
        // group 1 = "marks" = the run of '#' characters.
        let marks = m.groups.get(1).and_then(|g| g.as_ref()).map(|s| s.len()).unwrap_or(0);
        if marks >= 1 {
            return Some(marks);
        }
    }
    // Bold heading: `^\s*\*\*[^*\n]{1,120}\*\*\s*:?[ \t]*$`
    if !scan_bold_heading_re(line).is_empty() {
        return Some(7);
    }
    // HEADING_LEAD: keyword-led section titles.
    if scan_heading_lead(line) {
        return Some(1);
    }
    None
}
