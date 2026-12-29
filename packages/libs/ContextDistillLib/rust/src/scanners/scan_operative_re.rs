//! `scan_operative_re`: the scanner for Python `OPERATIVE_RE`.

use crate::python_text::{is_python_whitespace, word_boundary_at};
use super::scanner_match::ScannerMatch;
use super::case_insensitive_match::case_insensitive_match;
use super::to_chars::to_chars;

// 14. OPERATIVE_RE  (IGNORECASE, anchored to ^)  — 0 matches on corpus

/// Scanner for OPERATIVE_RE.
///
/// Python pattern: `^\s*(?:please\s+)?(?:amend|analyze|answer|check|compare|convert|describe|determine|edit|explain|extract|find|identify|list|review|revise|show|summarize|tell|update|verify|write)\b` (IGNORECASE)
///
/// Matches operative instructions at the start of a text.  0 matches
/// when applied to full `original` fields (the originals are diary
/// entries, not single user utterances).
///
/// No capturing groups.
pub fn scan_operative_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    if chars.is_empty() { return Vec::new(); }
    let mut pos = 0;
    while pos < chars.len() && is_python_whitespace(chars[pos]) { pos += 1; }
    // Optional "please\s+"
    let save = pos;
    if case_insensitive_match(&chars, pos, "please") {
        let p = pos + 6;
        if p < chars.len() && is_python_whitespace(chars[p]) {
            let mut p2 = p;
            while p2 < chars.len() && is_python_whitespace(chars[p2]) { p2 += 1; }
            pos = p2;
        } else {
            pos = save;
        }
    }
    let verbs = [
        "summarize", "identify", "determine", "describe", "explain",
        "extract", "compare", "convert", "analyze", "analyse", "update",
        "verify", "review", "revise", "amend", "answer", "check", "write",
        "find", "list", "show", "edit", "tell",
    ];
    for verb in &verbs {
        let n = verb.chars().count();
        if case_insensitive_match(&chars, pos, verb) && word_boundary_at(&chars, pos + n) {
            return vec![ScannerMatch::new(0, pos + n, &chars)];
        }
    }
    Vec::new()
}
