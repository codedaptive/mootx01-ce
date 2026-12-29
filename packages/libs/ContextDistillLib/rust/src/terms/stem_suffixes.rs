//! The fixed stemmer's suffix list, shared by `normalized_terms` and `query_terms`.

/// Suffixes tried in order by the fixed stemmer; the first match wins, and the
/// stem must stay longer than the suffix plus 3 characters.
pub(super) const STEM_SUFFIXES: &[&str] = &["ing", "ed", "es", "s"];
