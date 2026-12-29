// query_precision/stopwords.rs
//
// The `STOPWORDS` constant.

/// Stopwords and question words dropped from the query before the content-word
/// match, so the entity + attribute words carry the signal. A small closed
/// ASCII list — locale-free — covering the
/// function words and interrogatives that appear in every near-duplicate.
pub(super) const STOPWORDS: &[&str] = &[
    "what", "which", "who", "whom", "whose", "where", "when", "why", "how", "is",
    "are", "was", "were", "be", "been", "the", "a", "an", "of", "in", "on", "at",
    "to", "for", "and", "or", "its", "it", "this", "that", "these", "those",
];
