//! Whether a period ends an abbreviation rather than a sentence.

use crate::python_text::is_python_whitespace;
use super::abbreviation_shapes::{has_repeated_single_letter_abbrev, is_numbered_item_prefix, last_alpha_token_before_period};

/// Abbreviation set used by `_period_is_abbreviation`.
///
/// Mirrors Python `ABBREVIATIONS = frozenset({"dr", "e.g", "i.e", "jr",
/// "mr", "mrs", "ms", "prof", "sr", "u.s", "u.k", "vs"})`.
const ABBREVIATIONS: &[&str] = &[
    "dr", "e.g", "i.e", "jr", "mr", "mrs", "ms", "prof", "sr", "u.s", "u.k", "vs",
];

/// Return true if the period at `index` in `text` (code points) is an
/// abbreviation and should not trigger a sentence boundary.
///
/// Mirrors Python `_period_is_abbreviation(text, index)`.
///
/// Note: the Python version uses `re.fullmatch`, `re.search` internally.
/// This port uses hand-written character-level logic mirroring each branch.
pub(super) fn period_is_abbreviation(chars: &[char], index: usize) -> bool {
    // Branch 1: numbered item marker `\s*(?:[A-Za-z][A-Za-z ]{0,24}:\s*)?\d+\.` followed by text.
    // Find the start of the current line.
    let line_start = chars[..index]
        .iter()
        .rposition(|&c| c == '\n')
        .map_or(0, |p| p + 1);
    // line_prefix = chars[line_start..=index]
    let line_prefix_chars = &chars[line_start..index + 1];
    if is_numbered_item_prefix(line_prefix_chars) {
        let following: String = chars[index + 1..].iter().collect();
        if !following.trim_start_matches(is_python_whitespace).is_empty() {
            return true;
        }
    }

    // Branch 2: repeated single-letter abbreviations like "U.S.A."
    // `re.search(r"(?:\b[A-Za-z]\.){2,}$", prefix)` where prefix = text[max(0,index-24)..index+1]
    let pre_start = if index >= 24 { index - 24 } else { 0 };
    let prefix_chars = &chars[pre_start..index + 1];
    if has_repeated_single_letter_abbrev(prefix_chars) {
        return true;
    }

    // Branch 3: abbreviation token lookup; a single letter also needs an uppercase letter to follow.
    if let Some(token) = last_alpha_token_before_period(prefix_chars) {
        let lower_token = token.to_lowercase();
        if ABBREVIATIONS.contains(&lower_token.as_str()) {
            return true;
        }
        if token.len() == 1 {
            let following: String = chars[index + 1..].iter().collect();
            let trimmed = following.trim_start_matches(is_python_whitespace);
            if trimmed.chars().next().map_or(false, |c| c.is_uppercase()) {
                return true;
            }
        }
    }

    false
}
