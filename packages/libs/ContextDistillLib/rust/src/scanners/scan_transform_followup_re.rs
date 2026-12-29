//! `scan_transform_followup_re`: the scanner for Python `TRANSFORM_FOLLOWUP_RE`.

use crate::python_text::word_boundary_at;
use super::scanner_match::ScannerMatch;
use super::case_insensitive_match::case_insensitive_match;
use super::to_chars::to_chars;

// 25. TRANSFORM_FOLLOWUP_RE  (IGNORECASE)

/// Scanner for TRANSFORM_FOLLOWUP_RE.
///
/// Python pattern (alternation, IGNORECASE):
/// Alt 1: `\b(transform_word)\b[^\n]{0,120}\b(target_word)\b`
/// Alt 2: `\b(target_word)\b[^\n]{0,120}\b(transform_word)\b`
///
/// Matches text where a "transform" verb (adapt, convert, make, port,
/// rewrite, translate, turn) and a "target" noun (answer, code, example,
/// function, it, that, this) appear within 120 non-newline characters of
/// each other.
///
/// Python tries Alt 1 first at each position; if it fails, tries Alt 2.
/// Non-overlapping finditer advances past each match.
///
/// 506 matches across 240 rows in the corpus.
///
/// No capturing groups.
pub fn scan_transform_followup_re(text: &str) -> Vec<ScannerMatch> {
    const TRANSFORM_WORDS: &[&str] = &[
        "translate", "rewrite", "convert", "adapt", "turn", "make", "port",
    ];
    const TARGET_WORDS: &[&str] = &[
        "function", "example", "answer", "that", "code", "this", "it",
    ];

    let chars = to_chars(text);
    let n = chars.len();
    let mut results = Vec::new();
    let mut pos = 0;

    while pos < n {
        // Alt 1: transform word at pos → ≤120 non-newline chars → target word
        if let Some(m) = try_transform_pair(&chars, pos, TRANSFORM_WORDS, TARGET_WORDS) {
            results.push(m);
            pos = results.last().unwrap().end_cp;
            continue;
        }
        // Alt 2: target word at pos → ≤120 non-newline chars → transform word
        if let Some(m) = try_transform_pair(&chars, pos, TARGET_WORDS, TRANSFORM_WORDS) {
            results.push(m);
            pos = results.last().unwrap().end_cp;
            continue;
        }
        pos += 1;
    }
    results
}

/// Try to match `\b(word_a)\b[^\n]{0,120}\b(word_b)\b` starting at `pos`.
///
/// Returns the ScannerMatch if `chars[pos..]` starts with a word in
/// `set_a` at a word boundary and a word in `set_b` is found within 120
/// non-newline characters after set_a's end (also at a word boundary).
fn try_transform_pair(
    chars: &[char],
    pos: usize,
    set_a: &[&str],
    set_b: &[&str],
) -> Option<ScannerMatch> {
    // \b before pos
    if !word_boundary_at(chars, pos) {
        return None;
    }
    // Match one word from set_a at pos
    let a_word = set_a.iter().find(|&&w| {
        case_insensitive_match(chars, pos, w)
            && word_boundary_at(chars, pos + w.chars().count())
    })?;
    let a_end = pos + a_word.chars().count();

    // Scan [^\n]{0,120} for ALL words from set_b; pick the RIGHTMOST one.
    // Python's greedy `[^\n]{0,120}` means the engine tries to consume 120
    // chars first, then backtracks — so the winning set_b word is the LAST
    // one within the 120-char non-newline window.
    // [^\n]{0,120} allows up to 120 chars BETWEEN the two keywords.
    // scan checks from a_end (0 middle chars) through a_end+120 (120 middle chars),
    // so we need scan to reach a_end+120 — which requires max_scan = a_end+121.
    let max_scan = (a_end + 121).min(chars.len());
    let mut last_match: Option<ScannerMatch> = None;
    let mut scan = a_end;
    while scan < max_scan {
        if chars[scan] == '\n' {
            break; // [^\n] — newline terminates the window
        }
        if word_boundary_at(chars, scan) {
            for &b_word in set_b {
                let b_len = b_word.chars().count();
                if scan + b_len <= chars.len()
                    && case_insensitive_match(chars, scan, b_word)
                    && word_boundary_at(chars, scan + b_len)
                {
                    let match_end = scan + b_len;
                    let matched: String = chars[pos..match_end].iter().collect();
                    // Keep going — rightmost candidate wins (greedy semantics).
                    last_match = Some(ScannerMatch {
                        start_cp: pos,
                        end_cp: match_end,
                        groups: vec![Some(matched)],
                    });
                }
            }
        }
        scan += 1;
    }
    last_match
}
