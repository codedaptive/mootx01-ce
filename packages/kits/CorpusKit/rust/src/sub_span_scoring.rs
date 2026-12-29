//! Transient sub-span max-cosine scoring.
//!
//! Bounded, on-the-fly scoring pass over a candidate content set: each candidate's
//! `effective_dense_text` is segmented into token-window sub-spans, each sub-span is
//! embedded via the caller's provider, and the max cosine similarity against the query
//! embedding is returned per candidate.
//!
//! # Design invariants
//!
//! - **Zero persistence**: sub-span vectors are computed and discarded
//!   immediately. No storage write, no VectorStore interaction.
//! - **Compute bounded**: by the `SubSpanBudget`, not by the candidate pool
//!   or the corpus. The per-record byte cap bounds the windows one record can
//!   produce and the aggregate window budget bounds the `embed_float` calls
//!   one scoring call can make. Candidates are visited in the caller's order,
//!   so the caller decides which candidates the budget reaches first; the
//!   candidates the budget leaves without a window are reported as
//!   `unscored_ids` and keep their stored signals.
//! - **Cross-port determinism**: the token rule is an explicit scalar predicate (Unicode
//!   alphabetic or ASCII digit), not a platform segmenter, so both ports cut identical
//!   ranges for identical (text, window, overlap). The byte cap cuts at the same scalar
//!   boundary in both ports, and candidates are walked in the caller's order, so the same
//!   budget truncates the same candidates.
//! - **Cosine inline**: `cosine_similarity` is pure f32 arithmetic with no
//!   BLAS/NEON dependency — reproducible-within-config, not universally
//!   bit-identical across optimization levels, but functionally equivalent
//!   for the scoring comparison.
//! - **Silent degradation**: if the provider returns Err on `embed_float`,
//!   the candidate is skipped and the function returns an empty outcome. No
//!   panic, no error propagation to the caller.
//!
//! # Cross-port contract
//!
//! The segment text fed to the embedding provider for any given candidate
//! is identical in Swift and Rust for the same (text, window, overlap,
//! budget). Provider-identical scores result. The raw cosine values may
//! differ by float rounding, but the ranking is stable across ports.
//!
//! See also:
//! - `CorpusContentEngine::score_sub_spans` — the engine-level surface.
//! - `Corpus::score_sub_spans` — the chunk-based Corpus surface.
//! - GLK RecallDirector step 5.8 — the caller (both ports).

mod capped_text;
mod cosine_similarity;
mod default_overlap_tokens;
mod default_window_tokens;
mod score;
mod sub_span_budget;
mod sub_span_ranges;
mod sub_span_scoring_outcome;

pub use capped_text::capped_text;
pub use cosine_similarity::cosine_similarity;
pub use default_overlap_tokens::DEFAULT_OVERLAP_TOKENS;
pub use default_window_tokens::DEFAULT_WINDOW_TOKENS;
pub use score::score;
pub use sub_span_budget::SubSpanBudget;
pub use sub_span_ranges::sub_span_ranges;
pub use sub_span_scoring_outcome::SubSpanScoringOutcome;
