//! `scan_assistant_boilerplate_re`: the scanner for Python `ASSISTANT_BOILERPLATE_RE`.

use crate::python_text::is_python_whitespace;
use super::scanner_match::ScannerMatch;
use super::case_insensitive_match::case_insensitive_match;
use super::to_chars::to_chars;

// 16. ASSISTANT_BOILERPLATE_RE  (IGNORECASE | DOTALL)  — 0 matches

/// Scanner for ASSISTANT_BOILERPLATE_RE.
///
/// Python pattern (multi-alternative, IGNORECASE + DOTALL):
/// `^\s*(?:certainly|sure|of course)[.!,:\s]*(?:i(?:'d| will) be happy to)?\s*$`
/// `| ^\s*i hope this helps[.!?\s]*$`
/// `| ^\s*let me know if you (?:have|need)(?: any)? (?:questions|anything(?: else)?)[.!?\s]*$`
///
/// 0 matches on the 509-row corpus.
///
/// No capturing groups.
pub fn scan_assistant_boilerplate_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    if chars.is_empty() { return Vec::new(); }
    let n = chars.len();

    // Helper: strip leading whitespace, return new pos
    let skip_ws = |pos: usize, cs: &[char]| -> usize {
        let mut p = pos;
        while p < cs.len() && is_python_whitespace(cs[p]) { p += 1; }
        p
    };
    // Helper: check chars[p..] ends with only [.!?\s] or [.!,:\s] up to end
    let trail_to_end = |mut p: usize, cs: &[char], extra: &str| -> bool {
        while p < cs.len() {
            let c = cs[p];
            if c == '.' || c == '!' || c == '?' || is_python_whitespace(c) || extra.contains(c) { p += 1; }
            else { return false; }
        }
        true
    };

    let pos = skip_ws(0, &chars);

    // Alt 1: certainly|sure|of course
    for opener in &["certainly", "of course", "sure"] {
        let on = opener.chars().count();
        if case_insensitive_match(&chars, pos, opener) {
            let mut p = pos + on;
            // [.!,:\s]*
            while p < n && (chars[p] == '.' || chars[p] == '!' || chars[p] == ',' || chars[p] == ':' || is_python_whitespace(chars[p])) { p += 1; }
            // Optional: i('d| will) be happy to
            if case_insensitive_match(&chars, p, "i") {
                let p2 = p + 1;
                let has_contract = case_insensitive_match(&chars, p2, "'d be happy to") || case_insensitive_match(&chars, p2, " will be happy to");
                if has_contract {
                    let skip = if chars[p2] == '\'' { 14 } else { 16 };
                    p = p2 + skip;
                }
            }
            // \s*$
            while p < n && is_python_whitespace(chars[p]) { p += 1; }
            if p == n { return vec![ScannerMatch::new(0, n, &chars)]; }
        }
    }

    // Alt 2: i hope this helps
    if case_insensitive_match(&chars, pos, "i hope this helps") {
        let p = pos + 17;
        if trail_to_end(p, &chars, "?") { return vec![ScannerMatch::new(0, n, &chars)]; }
    }

    // Alt 3: let me know if you (have|need) (any)? (questions|anything(else)?)
    if case_insensitive_match(&chars, pos, "let me know if you ") {
        let mut p = pos + 19;
        let has_need = if case_insensitive_match(&chars, p, "have ") { p += 5; true }
                       else if case_insensitive_match(&chars, p, "need ") { p += 5; true }
                       else { false };
        if has_need {
            if case_insensitive_match(&chars, p, "any ") { p += 4; }
            let found = if case_insensitive_match(&chars, p, "questions") { p += 9; true }
                        else if case_insensitive_match(&chars, p, "anything else") { p += 13; true }
                        else if case_insensitive_match(&chars, p, "anything") { p += 8; true }
                        else { false };
            if found && trail_to_end(p, &chars, "?") {
                return vec![ScannerMatch::new(0, n, &chars)];
            }
        }
    }
    Vec::new()
}
