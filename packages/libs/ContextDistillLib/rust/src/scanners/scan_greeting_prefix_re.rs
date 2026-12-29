//! `scan_greeting_prefix_re`: the scanner for Python `GREETING_PREFIX_RE`.

use crate::python_text::is_python_whitespace;
use super::scanner_match::ScannerMatch;
use super::case_insensitive_match::case_insensitive_match;
use super::to_chars::to_chars;

// 9. GREETING_PREFIX_RE  (IGNORECASE, anchored to ^)
// Only matches at position 0. The corpus has 1 match: "Hi" at s=0, e=2.

/// Scanner for GREETING_PREFIX_RE.
///
/// Python pattern: `^\s*(?:(?:hi|hello|hey|good morning|good afternoon|good evening)(?:\s+there)?[!,.\s]*|(?:thanks|thank you)(?:\s+so much)?[!,.\s]+)` (IGNORECASE)
///
/// Anchored to start of string (`^`, no MULTILINE).  Matches common
/// greeting and thanks phrases.  On the 509-row corpus this matches
/// exactly once: "Hi" at position 0-2.
///
/// No capturing groups.
pub fn scan_greeting_prefix_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    if chars.is_empty() {
        return Vec::new();
    }
    let mut pos = 0;
    // \s*
    while pos < chars.len() && is_python_whitespace(chars[pos]) {
        pos += 1;
    }
    if pos >= chars.len() {
        return Vec::new();
    }

    // Try "thanks" / "thank you" first (longer, more specific)
    let thanks_phrases = ["thank you", "thanks"];
    let greeting_phrases = [
        "good morning",
        "good afternoon",
        "good evening",
        "hello",
        "hey",
        "hi",
    ];

    // Try thanks group
    for phrase in &thanks_phrases {
        if case_insensitive_match(&chars, pos, phrase) {
            let mut end = pos + phrase.chars().count();
            // Optional "\s+so much"
            let saved = end;
            if end < chars.len() && is_python_whitespace(chars[end]) {
                let mut ws_end = end;
                while ws_end < chars.len() && is_python_whitespace(chars[ws_end]) {
                    ws_end += 1;
                }
                if case_insensitive_match(&chars, ws_end, "so much") {
                    end = ws_end + 7;
                } else {
                    end = saved;
                }
            }
            // [!,.\s]+ (at least one for thanks)
            let trail_start = end;
            while end < chars.len()
                && (chars[end] == '!'
                    || chars[end] == ','
                    || chars[end] == '.'
                    || is_python_whitespace(chars[end]))
            {
                end += 1;
            }
            if end > trail_start {
                return vec![ScannerMatch::new(0, end, &chars)];
            }
            // If no trailing char, thanks alone doesn't match (needs [!,.\s]+)
        }
    }

    // Try greeting group
    for phrase in &greeting_phrases {
        if case_insensitive_match(&chars, pos, phrase) {
            let mut end = pos + phrase.chars().count();
            // Optional "\s+there"
            let saved = end;
            if end < chars.len() && is_python_whitespace(chars[end]) {
                let mut ws_end = end;
                while ws_end < chars.len() && is_python_whitespace(chars[ws_end]) {
                    ws_end += 1;
                }
                if case_insensitive_match(&chars, ws_end, "there") {
                    end = ws_end + 5;
                } else {
                    end = saved;
                }
            }
            // [!,.\s]* (zero or more for greetings — match is valid even without trail)
            while end < chars.len()
                && (chars[end] == '!'
                    || chars[end] == ','
                    || chars[end] == '.'
                    || is_python_whitespace(chars[end]))
            {
                end += 1;
            }
            return vec![ScannerMatch::new(0, end, &chars)];
        }
    }

    Vec::new()
}
