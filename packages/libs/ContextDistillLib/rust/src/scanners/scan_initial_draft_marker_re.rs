//! `scan_initial_draft_marker_re`: the scanner for Python `INITIAL_DRAFT_MARKER_RE`.

use crate::python_text::{is_python_whitespace, word_boundary_at};
use super::scanner_match::ScannerMatch;
use super::case_insensitive_match::case_insensitive_match;
use super::to_chars::to_chars;

// 13. INITIAL_DRAFT_MARKER_RE  (IGNORECASE)  — 0 matches on corpus

/// Scanner for INITIAL_DRAFT_MARKER_RE.
///
/// Python pattern: `\b(?:first|initial|original)\s+(?:chapter\s+)?(?:outline|draft|plan|version)\b` (IGNORECASE)
///
/// Mirror of REVISION_MARKER_RE for initial-draft phrases.
/// 0 matches on the 509-row corpus.
///
/// No capturing groups.
pub fn scan_initial_draft_marker_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    let mut results = Vec::new();
    let mut i = 0;
    let lead_words = ["original", "initial", "first"];
    let tail_words = ["outline", "draft", "plan", "version"];

    while i < chars.len() {
        if !word_boundary_at(&chars, i) { i += 1; continue; }
        let mut matched = false;
        for lead in &lead_words {
            let n = lead.len();
            if case_insensitive_match(&chars, i, lead) && word_boundary_at(&chars, i + n) {
                let mut pos = i + n;
                if pos >= chars.len() || !is_python_whitespace(chars[pos]) { continue; }
                while pos < chars.len() && is_python_whitespace(chars[pos]) { pos += 1; }
                let save = pos;
                if case_insensitive_match(&chars, pos, "chapter") {
                    let cp = pos + 7;
                    if cp < chars.len() && is_python_whitespace(chars[cp]) {
                        let mut cp2 = cp;
                        while cp2 < chars.len() && is_python_whitespace(chars[cp2]) { cp2 += 1; }
                        pos = cp2;
                    } else { pos = save; }
                }
                for tail in &tail_words {
                    let tn = tail.len();
                    if case_insensitive_match(&chars, pos, tail) && word_boundary_at(&chars, pos + tn) {
                        results.push(ScannerMatch::new(i, pos + tn, &chars));
                        i = pos + tn;
                        matched = true;
                        break;
                    }
                }
                if matched { break; }
            }
        }
        if !matched { i += 1; }
    }
    results
}
