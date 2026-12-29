//! Recipe → real GLK coordinator → CorpusKit lexical retrieval → SynapseKit
//! persisted span rows → recipe projection.
//!
//! Swift reference: MatchSpanHitTests.temporalDatedGrabKeepsFirstHitSpan,
//! temporalDatedGrabFillsPoolHitWithoutSpan, connectedAnchorAndWalkOnlySpans,
//! scopedMatchesSpansByID, distilledDefaultPreservesSpans,
//! distilledLearnedFallbackPreservesSpans and shapedSessionHybridUsesPageSpans.
//! Rust session_hybrid uses its documented shaped-GLK path, not Swift's pages.
//! The corpus provider opts out of floats with an empty vector; no coordinator
//! vector store is registered for binary retrieval. The span query encoder is
//! fixed. Retrieval, cosine selection, hydration, reduction, graph traversal
//! and row projection are the real dependencies.

mod support;

mod temporal_dated_grab;
mod connected_anchor_spans;
mod scoped_span_match;
mod distilled_and_shaped_spans;
