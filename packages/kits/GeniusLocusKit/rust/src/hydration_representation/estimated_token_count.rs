//! The library token estimate for a hydrated rendering.

/// The library's token estimate for a rendering, so the per-hit token counts
/// recall surfaces report equal the oracle's `distilled_tokens_est` for the
/// same text.
pub fn estimated_token_count(text: &str) -> i64 {
    context_distill_lib::digest::estimate_tokens(text) as i64
}
