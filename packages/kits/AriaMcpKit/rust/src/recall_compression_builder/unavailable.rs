//! `unavailable`: a scorer that refuses every call with one reason, so an
//! enabled but unusable request stays registered for explicit fallback.
use context_distill_lib::learned_evidence_compression::TokenScorer;
use super::unavailable_token_scorer::UnavailableTokenScorer;

pub(super) fn unavailable(reason:impl Into<String>)->std::sync::Arc<dyn TokenScorer> {
    std::sync::Arc::new(UnavailableTokenScorer {reason:reason.into()})
}
