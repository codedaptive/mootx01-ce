//! `scan_greeting_only_re`: the scanner for Python `GREETING_ONLY_RE`.

use crate::python_text::is_python_whitespace;
use super::scanner_match::ScannerMatch;
use super::case_insensitive_match::case_insensitive_match;
use super::to_chars::to_chars;

// 10. GREETING_ONLY_RE  (IGNORECASE)
//
// Python:
//   GREETING_ONLY_RE = re.compile(
//       r"^\s*(?:hi|hello|hey|good morning|good afternoon|good evening|thanks|"
//       r"thank you|bye|goodbye)(?:\s+(?:there|for now|so much))?[!,.\s]*$",
//       re.IGNORECASE,
//   )
//
// 0 matches on the 509-row corpus.

/// Scanner for GREETING_ONLY_RE.
///
/// Python pattern: `^\s*(?:hi|hello|...)(?:\s+(?:there|for now|so much))?[!,.\s]*$` (IGNORECASE)
///
/// Matches a string that consists ONLY of a greeting (with optional
/// suffix and punctuation).  On the 509-row corpus this produces 0 matches.
///
/// No capturing groups.
pub fn scan_greeting_only_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    if chars.is_empty() {
        return Vec::new();
    }
    let mut pos = 0;
    while pos < chars.len() && is_python_whitespace(chars[pos]) {
        pos += 1;
    }

    let greetings = [
        "goodbye", "thank you", "good morning", "good afternoon", "good evening",
        "hello", "thanks", "bye", "hey", "hi",
    ];
    let mut matched_end = None;
    for g in &greetings {
        if case_insensitive_match(&chars, pos, g) {
            let mut end = pos + g.chars().count();
            // Optional \s+ (there|for now|so much)
            let save = end;
            if end < chars.len() && is_python_whitespace(chars[end]) {
                let mut ws = end;
                while ws < chars.len() && is_python_whitespace(chars[ws]) { ws += 1; }
                let suffixes = ["for now", "so much", "there"];
                let mut found_suf = false;
                for suf in &suffixes {
                    if case_insensitive_match(&chars, ws, suf) {
                        end = ws + suf.chars().count();
                        found_suf = true;
                        break;
                    }
                }
                if !found_suf { end = save; }
            }
            // [!,.\s]*
            while end < chars.len()
                && (chars[end] == '!' || chars[end] == ',' || chars[end] == '.' || is_python_whitespace(chars[end]))
            {
                end += 1;
            }
            // $ — must reach end of string
            if end == chars.len() {
                matched_end = Some(end);
            }
            break;
        }
    }
    match matched_end {
        Some(end) => vec![ScannerMatch::new(0, end, &chars)],
        None => Vec::new(),
    }
}
