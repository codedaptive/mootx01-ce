//! `normalized_terms`: text to scored terms for deduplication and MMR.

use crate::scanners::scan_word_re;
use super::stem_suffixes::STEM_SUFFIXES;
use super::is_scoring_stopword::is_scoring_stopword;

/// Normalise text into scored terms for deduplication and MMR.
///
/// Mirrors Python `_normalized_terms(text: str) -> tuple[str, ...]`:
///
/// 1. Lowercase the text.
/// 2. Extract all `WORD_RE` tokens (`[A-Za-z0-9]+(?:['-][A-Za-z0-9]+)*`).
/// 3. Drop tokens in `SCORING_STOPWORDS` or shorter than 2 characters.
/// 4. Apply the small fixed stemmer (one pass, first matching suffix wins).
///
/// Python semantics note: `.lower()` is applied to the whole input string
/// before `WORD_RE.finditer`.  In the scorer this is always ASCII content,
/// so Rust `str::to_lowercase()` is equivalent.
pub fn normalized_terms(text: &str) -> Vec<String> {
    // Step 1: lowercase — mirrors Python `text.lower()` before finditer.
    let lowered = text.to_lowercase();

    // Step 2: extract WORD_RE tokens on the lowercased text.
    // scan_word_re returns matches with code-point offsets; we use
    // groups[0] (the full match string) directly.
    let word_matches = scan_word_re(&lowered);

    let mut terms: Vec<String> = Vec::new();

    for m in &word_matches {
        let word_ref = match m.groups.first().and_then(|g| g.as_ref()) {
            Some(s) => s.as_str(),
            None => continue,
        };

        // Step 3a: length < 2 → drop.
        if word_ref.len() < 2 {
            continue;
        }

        // Step 3b: stopword → drop.
        if is_scoring_stopword(word_ref) {
            continue;
        }

        // Step 4: fixed stemmer; first matching suffix wins.
        let mut word = word_ref.to_string();
        for &suffix in STEM_SUFFIXES {
            if word.ends_with(suffix) && word.len() > suffix.len() + 3 {
                word.truncate(word.len() - suffix.len());
                break;
            }
        }

        terms.push(word);
    }

    terms
}
