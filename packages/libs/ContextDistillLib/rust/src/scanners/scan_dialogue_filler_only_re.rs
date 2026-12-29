//! `scan_dialogue_filler_only_re`: the scanner for Python `DIALOGUE_FILLER_ONLY_RE`.

use crate::python_text::is_python_whitespace;
use super::scanner_match::ScannerMatch;
use super::case_insensitive_match::case_insensitive_match;
use super::to_chars::to_chars;

// 11. DIALOGUE_FILLER_ONLY_RE  (IGNORECASE)  — 0 matches on corpus

/// Scanner for DIALOGUE_FILLER_ONLY_RE.
///
/// Python pattern: `^\s*(?:exactly|precisely|absolutely|sure|right|okay|ok|oh, tell me about it|that's great|...)[!.\s]*$` (IGNORECASE)
///
/// Matches dialogue filler phrases as the entire string content.
/// 0 matches on the 509-row corpus.
///
/// No capturing groups.
pub fn scan_dialogue_filler_only_re(text: &str) -> Vec<ScannerMatch> {
    // Pattern:
    // r"^\s*(?:exactly|precisely|absolutely|sure|right|okay|ok|"
    // r"oh[, ]+tell me about it|that(?:'s| is) (?:great|wonderful|lovely|"
    // r"fantastic)(?: to hear)?)[!.\s]*$"
    let chars = to_chars(text);
    if chars.is_empty() { return Vec::new(); }
    let mut pos = 0;
    while pos < chars.len() && is_python_whitespace(chars[pos]) { pos += 1; }

    // Simple fillers (order: longer first to avoid prefix shadowing)
    let simple = [
        "precisely", "absolutely", "exactly", "right", "okay", "sure", "ok",
    ];
    for s in &simple {
        if case_insensitive_match(&chars, pos, s) {
            let mut end = pos + s.chars().count();
            while end < chars.len() && (chars[end] == '!' || chars[end] == '.' || is_python_whitespace(chars[end])) { end += 1; }
            if end == chars.len() { return vec![ScannerMatch::new(0, end, &chars)]; }
        }
    }
    // "oh[, ]+tell me about it"
    if case_insensitive_match(&chars, pos, "oh") {
        let mut p = pos + 2;
        while p < chars.len() && (chars[p] == ',' || chars[p] == ' ') { p += 1; }
        if case_insensitive_match(&chars, p, "tell me about it") {
            let mut end = p + 16;
            while end < chars.len() && (chars[end] == '!' || chars[end] == '.' || is_python_whitespace(chars[end])) { end += 1; }
            if end == chars.len() { return vec![ScannerMatch::new(0, end, &chars)]; }
        }
    }
    // "that('s| is) (great|wonderful|lovely|fantastic)(?: to hear)?"
    if case_insensitive_match(&chars, pos, "that") {
        let mut p = pos + 4;
        let found = if case_insensitive_match(&chars, p, "'s") { p += 2; true }
                    else if case_insensitive_match(&chars, p, " is") { p += 3; true }
                    else { false };
        if found {
            if p < chars.len() && chars[p] == ' ' { p += 1; }
            for adj in &["wonderful", "fantastic", "lovely", "great"] {
                if case_insensitive_match(&chars, p, adj) {
                    let mut end = p + adj.chars().count();
                    if case_insensitive_match(&chars, end, " to hear") { end += 8; }
                    while end < chars.len() && (chars[end] == '!' || chars[end] == '.' || is_python_whitespace(chars[end])) { end += 1; }
                    if end == chars.len() { return vec![ScannerMatch::new(0, end, &chars)]; }
                    break;
                }
            }
        }
    }
    Vec::new()
}
