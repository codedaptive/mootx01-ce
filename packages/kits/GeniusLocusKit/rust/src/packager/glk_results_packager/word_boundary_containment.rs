// packager/glk_results_packager/word_boundary_containment.rs — the m4 test:
// distinctive answer words found in the top citation.
use super::GLKResultsPackager;

impl GLKResultsPackager {
    /// Returns `true` iff the fraction of DISTINCTIVE words from `answer` that
    /// appear in `citation` meets or exceeds `threshold`.
    ///
    /// "Distinctive" = words longer than 3 characters AND not in the stopword list.
    /// When all answer words are short/stopwords (empty distinctive set), containment
    /// is indeterminate and returns `true`.
    pub(super) fn word_boundary_containment(&self, answer: &str, citation: &str, threshold: f64) -> bool {
        const STOPWORDS: &[&str] = &[
            "the", "and", "for", "that", "this", "with", "from", "have", "not",
            "are", "was", "were", "been", "they", "their", "there", "what",
            "when", "where", "which", "will", "would", "could", "should", "about",
        ];

        // Lowercased word tokens, split on the delimiter set below. Hyphens and
        // underscores are NOT delimiters, so compound tokens like "state-of-the-art"
        // or "search_engine" stay one word. Using `!is_alphanumeric()` as the
        // predicate would split on hyphens and underscores.
        // Filter: length > 3 AND not a stopword.
        const DELIMITERS: &str = " \t\n.,;:!?\"'()[]{}";
        let answer_words: Vec<String> = answer
            .split(|c: char| DELIMITERS.contains(c))
            .filter(|w| !w.is_empty())
            .map(|w| w.to_lowercase())
            .filter(|w| w.len() > 3 && !STOPWORDS.contains(&w.as_str()))
            .collect();

        if answer_words.is_empty() {
            // All answer words are short/stopwords: containment indeterminate → true.
            return true;
        }

        let source_words: std::collections::HashSet<String> = citation
            .split(|c: char| DELIMITERS.contains(c))
            .filter(|w| !w.is_empty())
            .map(|w| w.to_lowercase())
            .collect();

        let contained = answer_words
            .iter()
            .filter(|w| source_words.contains(w.as_str()))
            .count();

        (contained as f64 / answer_words.len() as f64) >= threshold
    }
}
