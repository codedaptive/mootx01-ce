//! `SCORING_STOPWORDS`: the extended stopword set for scoring and deduplication.

/// Extended stopword set used for scoring and deduplication (Python `SCORING_STOPWORDS`).
pub const SCORING_STOPWORDS: &[&str] = &[
    // Base STOPWORDS
    "really", "very", "quite", "actually", "basically",
    "literally", "honestly", "frankly", "anyway", "please",
    // Extended grammatical stopwords
    "a", "an", "the", "and", "as", "at", "be", "been", "being", "by",
    "for", "from", "in", "of", "on", "or", "that", "this", "to",
    "was", "were", "with", "you", "your", "we", "our", "they", "their",
    "it", "its", "i", "my", "me",
];
