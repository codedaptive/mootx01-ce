//! SessionHybridFusion: post-processing boosts for the "session_hybrid" named
//! RecallShape preset.
//!
//! Applied by `shaped_recall::run()` AFTER the GLK shaped recall returns its
//! ranked hit list, before the final limit-and-project step.
//!
//! Two composable boost mechanisms:
//!
//!   1. TEMPORAL WINDOW BOOST — amplifies drawers whose `event_time` falls
//!      within the session window expressed by `CreatedAfter`/`CreatedBefore`
//!      in the filter chain. Active only when at least one temporal bound is
//!      present; a no-op otherwise.
//!
//!   2. SPEAKER-AWARE BOOST — amplifies drawers authored by the MCP server
//!      (`drawer.channel() == Channel::McpAgent`) when the query references the
//!      assistant's own prior statements. Active only when self-reference query
//!      patterns are detected.
//!
//! EVIDENCE GATE INVARIANT:
//! The boosts are applied as a SECONDARY sort key over the primary rank order.
//! Max combined boost = 0.006 (temporal_boost_max + speaker_boost_max). For the
//! invariant to hold, frame-only hits must sit at rank >= 36, where their boosted
//! score (1/(36+61) + 0.006 ≈ 0.0163) stays below a rank-0 hit (1/61 ≈ 0.0164).
//! Session-hybrid callers should ensure a gap of at least 36 evidence-bearing
//! hits ahead of any frame-only hit to preserve this guarantee.
//!
//! DETERMINISM:
//! All inputs are caller-supplied (drawer fields and absolute filter bounds).
//! No system-clock calls inside the math. Identical inputs → identical output.

mod boost;
mod cue_terms_cap;
mod extract_temporal_window;
mod is_self_reference_query;
mod query_to_cue_terms;

pub use boost::boost;
pub use cue_terms_cap::CUE_TERMS_CAP;
pub use extract_temporal_window::extract_temporal_window;
pub use is_self_reference_query::is_self_reference_query;
pub use query_to_cue_terms::query_to_cue_terms;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
