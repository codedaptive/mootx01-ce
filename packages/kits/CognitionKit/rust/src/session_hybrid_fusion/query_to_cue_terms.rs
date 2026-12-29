//! Query-to-cue-terms conversion for the lexical rerank lane.

use super::CUE_TERMS_CAP;

/// Convert a raw query string to bounded cue terms for the lexical rerank lane.
///
/// Splits on whitespace, drops empty tokens, and caps at `CUE_TERMS_CAP` to
/// prevent the rerank loop from becoming quadratic in query length.
///
/// The current `run_session_hybrid` path uses the shaped GLK recall preset, which
/// internalises bm25/dense weight steering, rather than a separate cue-term rerank
/// pass. This function keeps the cap in place and testable for when the rerank
/// path is extended.
pub fn query_to_cue_terms(query: &str) -> Vec<String> {
    query
        .split_whitespace()
        .filter(|t| !t.is_empty())
        .take(CUE_TERMS_CAP)
        .map(|t| t.to_string())
        .collect()
}
