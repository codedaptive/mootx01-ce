//! `scan_tag_line_with_body`: the tag of a tag line and where its body starts.

use crate::python_text::{is_python_whitespace, py_strip};

/// Full tag-line match: returns `(speaker_lowercase, body_cp_offset)` where
/// `body_cp_offset` is the code-point index of group 2 start (`match.start(2)`)
/// within `line`.  Mirrors Python `_known_speaker(line)` companion logic:
///   `return speaker, match.start(2)`.
///
/// `TAG_LINE = re.compile(r"^\s*([A-Za-z][A-Za-z0-9_ -]{0,23}):\s*(.*)$")`
/// Group 2 starts after the colon and any following whitespace.
pub(crate) fn scan_tag_line_with_body(line: &str) -> Option<(String, usize)> {
    let chars: Vec<char> = line.chars().collect();
    let n = chars.len();
    let mut i = 0;

    // Skip ^\s*
    while i < n && is_python_whitespace(chars[i]) {
        i += 1;
    }
    if i >= n || !chars[i].is_ascii_alphabetic() {
        return None;
    }
    let tag_start = i;
    i += 1;
    while i < n && (i - tag_start) < 24 {
        let c = chars[i];
        if c.is_ascii_alphanumeric() || c == '_' || c == ' ' || c == '-' {
            i += 1;
        } else {
            break;
        }
    }
    if i >= n || chars[i] != ':' {
        return None;
    }
    let tag_end = i;
    i += 1; // skip ':'

    // Skip \s* after colon — these are the whitespace chars in `:\s*`.
    while i < n && is_python_whitespace(chars[i]) {
        i += 1;
    }
    // Python `.` excludes LF, and `$` permits only one trailing LF. An
    // internal LF after the body begins therefore rejects the entire match.
    // The preceding greedy `\s*` may itself consume any leading body newlines.
    if chars[i..].iter().position(|&c| c == '\n').is_some_and(|offset| i + offset + 1 != n) {
        return None;
    }
    // i is now the code-point offset of group 2 start (match.start(2)).
    let body_cp = i;

    let tag: String = py_strip(&chars[tag_start..tag_end]).iter().collect();
    Some((tag.to_lowercase(), body_cp))
}
