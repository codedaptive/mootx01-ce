//! `scan_turn_filler_re`: the scanner for Python `TURN_FILLER_RE`.

use crate::python_text::is_python_whitespace;
use super::scanner_match::ScannerMatch;
use super::case_insensitive_match::case_insensitive_match;
use super::to_chars::to_chars;

// 15. TURN_FILLER_RE  (IGNORECASE)  — 0 matches on corpus

/// Scanner for TURN_FILLER_RE.
///
/// Python pattern: `^\s*(?:acknowledged|noted|received|ok(?:ay)?|sure|thanks|thank you|got it|understood|sounds good|great|perfect|exactly|absolutely|you(?:'re| are) welcome)[.!\s]*$` (IGNORECASE)
///
/// 0 matches on the 509-row corpus.
///
/// No capturing groups.
pub fn scan_turn_filler_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    if chars.is_empty() { return Vec::new(); }
    let mut pos = 0;
    while pos < chars.len() && is_python_whitespace(chars[pos]) { pos += 1; }
    // Order does not change the result: each phrase is tried in turn, and a match
    // is accepted only when the `[.!\s]*` tail reaches the end of the text.
    let phrases = [
        "acknowledged", "sounds good", "thank you", "understood", "received",
        "absolutely", "you're welcome", "you are welcome",
        "exactly", "got it", "perfect", "thanks", "noted", "great", "okay",
        "sure", "ok",
    ];
    for phrase in &phrases {
        let n = phrase.chars().count();
        if case_insensitive_match(&chars, pos, phrase) {
            let mut end = pos + n;
            while end < chars.len() && (chars[end] == '.' || chars[end] == '!' || is_python_whitespace(chars[end])) { end += 1; }
            if end == chars.len() { return vec![ScannerMatch::new(0, end, &chars)]; }
        }
    }
    Vec::new()
}
