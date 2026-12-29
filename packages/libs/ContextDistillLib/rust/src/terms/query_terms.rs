//! `query_terms`: text to query terms, dropping query stopwords.

use crate::scanners::scan_word_re;
use super::stem_suffixes::STEM_SUFFIXES;
use super::is_query_stopword::is_query_stopword;

/// Normalise text for query-term extraction (drops query-specific stopwords).
///
/// Used by `_query_terms` in `distill_plus_converter.py`.
///
/// Mirrors Python `_query_terms`:
/// ```python
/// return {term for term in _normalized_terms(text)
///         if term not in QUERY_STOPWORDS and len(term) >= 3}
/// ```
/// Note: the length gate is `>= 3` (not `>= 2`), matching the Python oracle.
/// Terms shorter than 3 characters after stemming are dropped even if they
/// are not in QUERY_STOPWORDS.
pub fn query_terms(text: &str) -> std::collections::HashSet<String> {
    let lowered = text.to_lowercase();
    let word_matches = scan_word_re(&lowered);
    let mut result = std::collections::HashSet::new();
    for m in &word_matches {
        let word_ref = match m.groups.first().and_then(|g| g.as_ref()) {
            Some(s) => s.as_str(),
            None => continue,
        };
        // _normalized_terms drops len < 2; query_terms further requires len >= 3.
        if word_ref.len() < 2 {
            continue;
        }
        if is_query_stopword(word_ref) {
            continue;
        }
        // Apply stemmer.
        let mut word = word_ref.to_string();
        for &suffix in STEM_SUFFIXES {
            if word.ends_with(suffix) && word.len() > suffix.len() + 3 {
                word.truncate(word.len() - suffix.len());
                break;
            }
        }
        // Python _query_terms: `len(term) >= 3` applied AFTER normalisation.
        // Terms that survive scoring-stopword filter but are shorter than 3
        // chars are still dropped here (e.g. "ai" which is len=2).
        if word.len() < 3 {
            continue;
        }
        result.insert(word);
    }
    result
}
