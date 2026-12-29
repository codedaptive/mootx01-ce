//! `is_scoring_stopword`: membership test for `SCORING_STOPWORDS`.

use super::scoring_stopwords::SCORING_STOPWORDS;

/// Return true if `word` is in `SCORING_STOPWORDS`.
///
/// Both `word` and the set entries are already lowercase ASCII, so
/// comparison is a simple equality check.
#[inline]
pub fn is_scoring_stopword(word: &str) -> bool {
    SCORING_STOPWORDS.contains(&word)
}
