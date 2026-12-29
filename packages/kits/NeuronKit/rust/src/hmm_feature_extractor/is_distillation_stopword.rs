// hmm_feature_extractor/is_distillation_stopword.rs
//
// The `is_distillation_stopword` function.

use super::DISTILLATION_STOPWORDS;

/// Returns true iff `lower` (an already-lowercased token) is a distillation
/// stopword. Linear scan over the fixed set — the set is small and the scan
/// runs once per token.
pub(super) fn is_distillation_stopword(lower: &str) -> bool {
    DISTILLATION_STOPWORDS.contains(&lower)
}
