//! `is_query_stopword` and the task-instruction words it adds to `SCORING_STOPWORDS`.

use super::is_scoring_stopword::is_scoring_stopword;

/// Query-stopword set — extends SCORING_STOPWORDS with task-instruction words.
///
/// Mirrors Python:
/// ```python
/// QUERY_STOPWORDS = SCORING_STOPWORDS | frozenset({
///     "answer", "analyze", "check", "compare", "convert", "describe",
///     "document", "explain", "extract", "find", "following", "identify",
///     "list", "question", "review", "show", "summarize", "tell", "text",
///     "verify", "write",
/// })
/// ```
const QUERY_STOPWORDS_EXTRA: &[&str] = &[
    "answer", "analyze", "check", "compare", "convert", "describe",
    "document", "explain", "extract", "find", "following", "identify",
    "list", "question", "review", "show", "summarize", "tell", "text",
    "verify", "write",
];

/// Return true if `word` is in `QUERY_STOPWORDS`.
#[inline]
pub fn is_query_stopword(word: &str) -> bool {
    is_scoring_stopword(word) || QUERY_STOPWORDS_EXTRA.contains(&word)
}
