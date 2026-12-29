//! `scan_revision_marker_re`: the scanner for Python `REVISION_MARKER_RE`.

use crate::python_text::{is_python_whitespace, word_boundary_at};
use super::scanner_match::ScannerMatch;
use super::case_insensitive_match::case_insensitive_match;
use super::to_chars::to_chars;

// 12. REVISION_MARKER_RE  (IGNORECASE)

/// Scanner for REVISION_MARKER_RE.
///
/// Python pattern: `\b(?:revised|updated|final)\s+(?:chapter\s+)?(?:outline|draft|plan|version)\b` (IGNORECASE)
///
/// Matches revision-marker phrases like "revised outline", "final draft",
/// "updated version", "final chapter outline".  8 matches on the corpus.
///
/// No capturing groups.
pub fn scan_revision_marker_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    let mut results = Vec::new();
    let mut i = 0;
    let lead_words = ["revised", "updated", "final"];
    let tail_words = ["outline", "draft", "plan", "version"];

    while i < chars.len() {
        if !word_boundary_at(&chars, i) {
            i += 1;
            continue;
        }
        // Try each lead word
        let mut matched = false;
        for lead in &lead_words {
            let n = lead.len(); // all ASCII
            if case_insensitive_match(&chars, i, lead)
                && word_boundary_at(&chars, i + n)
            {
                let mut pos = i + n;
                // \s+
                if pos >= chars.len() || !is_python_whitespace(chars[pos]) {
                    continue;
                }
                while pos < chars.len() && is_python_whitespace(chars[pos]) { pos += 1; }
                // Optional "chapter\s+"
                let save = pos;
                if case_insensitive_match(&chars, pos, "chapter") {
                    let cp = pos + 7;
                    if cp < chars.len() && is_python_whitespace(chars[cp]) {
                        let mut cp2 = cp;
                        while cp2 < chars.len() && is_python_whitespace(chars[cp2]) { cp2 += 1; }
                        pos = cp2;
                    } else {
                        pos = save;
                    }
                }
                // Tail word
                for tail in &tail_words {
                    let tn = tail.len();
                    if case_insensitive_match(&chars, pos, tail)
                        && word_boundary_at(&chars, pos + tn)
                    {
                        results.push(ScannerMatch::new(i, pos + tn, &chars));
                        i = pos + tn;
                        matched = true;
                        break;
                    }
                }
                if matched { break; }
            }
        }
        if !matched {
            i += 1;
        }
    }
    results
}
