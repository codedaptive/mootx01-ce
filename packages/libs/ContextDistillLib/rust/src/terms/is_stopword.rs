//! `is_stopword` and the basic filler-word set it checks.

/// Basic filler-word set (Python `STOPWORDS`).
const STOPWORDS: &[&str] = &[
    "really", "very", "quite", "actually", "basically",
    "literally", "honestly", "frankly", "anyway", "please",
];

/// Return true if `word` is in `STOPWORDS` (basic filler-word set).
#[inline]
pub fn is_stopword(word: &str) -> bool {
    STOPWORDS.contains(&word)
}
