//! The retrieval-time cross-encoder stage.
//!
//! Step 5.95 of `recall_union_best`, after every lane has filled the
//! candidate rows and before normalisation, the formula, the Ranker and the
//! admission gate. The stage takes a POOL of frame-admissible rows, scores
//! (query, span) pairs for the first `head` of them with a pair classifier,
//! and writes each scored row's best logit into the `cross` column. It
//! reorders nothing and blends nothing: under a directive of `Apply` the
//! Ranker's `CrossRerank` formula ranks scored rows by their logit above
//! every unscored row (no reciprocal-rank fusion; the profile's `rrf_k` is
//! only copied into the strict-transcript receipt). The stage runs when the
//! request carries `RerankDirective { action: Apply }`, under the developer
//! signal log, or when the selected formula reads the column; an absent
//! directive is bypass.
//!
//! The pool's order is the server's candidate pick (`recall_settings`):
//! `Score` takes the rows by their raw score (`final` before normalisation),
//! higher first, ties by id; `Legacy` by each row's best rank in any lane
//! (span included, `bm25` the plan-depth lexical rank), ties by id. Its size,
//! the head and the spans are the server's recall effort level
//! (`CrossEncoderEffort`), each replaced by the estate manifest key when
//! present (`provisioned_cross_encoder_limits`).
//!
//! An apply with a packaged profile widens the lanes' presentation cut to the
//! stage's pool before they run (the coordinator raises the lane request's
//! limit; frontier_k is unchanged), and the caller's limit is re-applied
//! after the Ranker. A bypass or an unknown profile never widens and is
//! byte-identical to a request without a directive.
//!
//! This module holds the pure parts (the pool order, the span selection and
//! the report) so the shared fixtures exercise exactly the code the
//! coordinator runs. The scorer's lifecycle (checked at open, loaded at the
//! first rerank, released when idle, retried after a failed load) is
//! cross_encoder_lifecycle.rs; the manifest limits and the column step live
//! in coordinator/provisioned_cross_encoder_limits.rs and
//! coordinator/score_cross_column.rs.

mod classify_transcript;
mod cross_encoder_limits;
mod cross_encoder_report;
mod cross_encoder_status;
mod degraded_stage;
mod pool_order;
mod pool_row;
mod select_spans;
mod select_strict_spans;
mod strict_transcript_evidence;
mod strict_transcript_pool;
mod transcript_eligibility;

#[cfg(test)]
mod strict_transcript_pool_tests;

/// Degrade reasons (`CrossEncoderReport::reason` on `Degraded`).
pub mod reason;

pub use classify_transcript::classify_transcript;
pub use cross_encoder_limits::CrossEncoderLimits;
pub use cross_encoder_report::CrossEncoderReport;
pub use cross_encoder_status::CrossEncoderStatus;
pub use degraded_stage::DEGRADED_STAGE;
pub use pool_order::pool_order;
pub use pool_row::PoolRow;
pub use select_spans::select_spans;
pub use select_strict_spans::select_strict_spans;
pub use strict_transcript_evidence::StrictTranscriptEvidence;
pub use strict_transcript_pool::strict_transcript_pool;
pub use transcript_eligibility::TranscriptEligibility;
