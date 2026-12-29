//! Recall discrimination / confidence metric.
//!
//! A pure, scale-independent helper that classifies how well a ranked recall
//! result distinguishes its top hit from the rest of the list.
//!
//! This is a CONFIDENCE HEURISTIC, not a ranking signal. It is computed from
//! the scores the recall tools ALREADY have and is appended to the tool result
//! so the calling AI can interpret low-discrimination results correctly (treat
//! as effectively unranked, prefer lexical modes) rather than acting on noise.
//!
//! ## Dense-lane dark cap (saturation discount)
//!
//! When no span rerank stage is registered for the estate, the ranking is
//! lexical/BM25 only: the span stage is the one dense provider in the product.
//! A pure-lexical ranking CAN produce a high score-gap
//! (e.g. one memory contains the exact query token, others do not), but the
//! relative-gap classification alone overstates the signal when no semantic
//! lane contributed — the saturation discount is missing. With a span rerank
//! stage registered the encoder reorders the lexical head, so the ranking
//! carries a semantic signal. When the predicate is true the result is capped
//! at `Medium` and a caveat is appended to the result line.
//! Apply via `result_line_with_dense_dark(level, dense_lane_dark)`.
//! Compute the predicate via `dense_lane_dark(span_rerank_registered)`.
//!
//! ## Parity contract
//!
//! Swift and Rust must produce identical [`DiscriminationLevel`] for the same
//! score vector. The named threshold constants (in `recall_discrimination/classify.rs`)
//! are mirrored verbatim in `RecallDiscrimination.swift`. The dense-lane-dark cap
//! and caveat wording are also mirrored; any change must be applied to both ports
//! simultaneously.
//!
//! ## Algorithm (scale-independent)
//!
//! Given ordered scores s0 ≥ s1 ≥ … ≥ s_{n-1}:
//!   - n < 2                                    → `Single`
//!   - topGap = (s0 - s1) / max(|s0|, EPS)
//!   - spread  = (s0 - sLast) / max(|s0|, EPS)
//!   - `Low`    if topGap < LOW_MARGIN && spread < LOW_SPREAD
//!   - `High`   if topGap >= HIGH_MARGIN
//!   - else     `Medium`
//!
//! Thresholds are heuristic defaults — tune with real estate data; do NOT rank
//! with these values.

mod classify;
mod dense_lane_dark;
mod discrimination_level;
mod result_line;
mod result_line_base;
mod result_line_with_dense_dark;

pub use classify::classify;
pub use dense_lane_dark::dense_lane_dark;
pub use discrimination_level::DiscriminationLevel;
pub use result_line::result_line;
use result_line_base::result_line_base;
pub use result_line_with_dense_dark::result_line_with_dense_dark;

#[cfg(test)]
mod classify_tests;
#[cfg(test)]
mod dense_lane_dark_tests;
#[cfg(test)]
mod result_line_tests;
