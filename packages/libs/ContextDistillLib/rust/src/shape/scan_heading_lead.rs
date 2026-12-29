//! `scan_heading_lead`: whether a line starts with a document-heading keyword.

use crate::python_text::{is_python_whitespace, py_ignorecase_eq, py_word_char};

/// Return true if `line` starts with a document-heading keyword.
///
/// Mirrors Python's HEADING_LEAD regex with `re.IGNORECASE`:
///   `^\s*(?:chapter|section|part|act|scene|title|book summary)\b`
///
/// Match one source scalar per keyword scalar under Python re.IGNORECASE;
/// expansions from full casefold must not change the keyword's boundary offset.
pub(crate) fn scan_heading_lead(line: &str) -> bool {
    const KEYWORDS: &[&str] = &[
        "chapter",
        "section",
        "part",
        "act",
        "scene",
        "title",
        "book summary",
    ];

    let chars: Vec<char> = line.chars().collect();
    let start = chars.iter().position(|&c| !is_python_whitespace(c)).unwrap_or(chars.len());
    let trimmed = &chars[start..];
    for keyword in KEYWORDS {
        let length = keyword.len(); // Keywords are ASCII; length is also a scalar count.
        if trimmed.len() >= length
            && trimmed.iter().zip(keyword.chars()).all(|(&a, b)| py_ignorecase_eq(a, b))
            && (trimmed.len() == length || !py_word_char(trimmed[length]))
        {
            return true;
        }
    }
    false
}
