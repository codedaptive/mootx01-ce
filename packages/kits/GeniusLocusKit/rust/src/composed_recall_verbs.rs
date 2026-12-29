//! The handle-scoped atomics of composed recall
//! (DECISION_REVISION_TRACE_RECALL § 3): the operators that read the estate.
//! Each is one coordinator verb over reads GLK already owns, and hands what it
//! read to the pure operators in `composed_recall_operators.rs`:
//!
//! ```text
//! chain_walk        one batched tunnel read per depth step
//!                   (`active_tunnels_touching`)
//! bound_rows        the frame-aware by-id load (`get_drawers_matching_frame`)
//! tunnels_among     one outgoing batched tunnel read, both ends in the set
//! score_units_bm25  one scoped CorpusKit BM25 read over every member
//! span_scores /     the span encoder's query vector, the members' resident
//! score_units_span  span rows, `span_rerank::score` (no body)
//! apply_revisions   one batched `supersedes` read plus a by-id load
//! hydrate_units     the counted hydration gate
//! ```
//!
//! Bodies are returned once, by `hydrate_units`, for what is returned; every
//! other verb works on ids, times, tunnel ends and indexed signal reads. The
//! two by-id loads before it (`bound_rows`, `apply_revisions`) read at
//! `Structured` through LocusKit's `get_drawers_at`, which never reads the
//! body out of storage. Every verb returns `EstateNotOpen` for a stale
//! handle.

mod apply_revisions;
mod bm25_failure;
mod bound_rows;
mod chain_walk;
mod hydrate_units;
mod ids;
mod score_units_bm25;
mod score_units_fact_at;
mod score_units_span;
mod span_scores;
mod tunnels_among;

pub(crate) use bm25_failure::bm25_failure;
