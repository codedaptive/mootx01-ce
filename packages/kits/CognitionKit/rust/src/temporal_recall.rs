//! Query-date window recipe. Design record: DECISION_SEARCH_STRATEGY_RECIPES_2026-08-19, item 4.
//!
//! Stages (sequencing only; parse and window math live in
//! neuron_kit::query_date_window):
//!   a. Window resolution. Explicit from/to win. Otherwise the query is parsed.
//!      A month-only expression expands against the coarse pool's event-time years.
//!   b. GLK fetch: the same coarse high-recall grab as precise_recall, at `.full`
//!      hydration so one round-trip carries bodies. Selection is body-free.
//!   b'. Dated grab (ruling Q1): a second fetch by date (EventAfter/EventBefore over
//!      the max-padded windows) is unioned into the pool. Date-matched evidence that
//!      no text lane surfaces still becomes a candidate.
//!   c. Window application with sliding expansion (ruling Q2): the window widens
//!      ±1 day at a time while members < limit, to a hard cap of ±10 days. Each
//!      member carries its pad distance.
//!   c''. Within-window re-rank (ruling Q3): members are affinity-folded with the
//!      precise_recall composition machinery, then ordered pad-first (date proximity
//!      primary, affinity secondary). Bounded by TEMPORAL_RERANK_CAP. Overflow keeps
//!      coarse order after the folded block.
//!   d. Survivor bodies come from the pre-fetched map (late hydration).
//!
//! Read-only and deterministic. No clock enters the ranking path. `now` is the
//! coordinator telemetry parameter.

mod epoch_ms_to_iso;
mod explicit_bound;
mod iso_to_epoch_ms;
mod run;
mod temporal_default_pool;
mod temporal_grab;
mod temporal_match;
mod temporal_max_pad_days;
mod temporal_recall_outcome;
mod temporal_rerank_cap;
mod temporal_window_mode;

pub use epoch_ms_to_iso::epoch_ms_to_iso;
pub use iso_to_epoch_ms::iso_to_epoch_ms;
pub use run::run;
pub use temporal_default_pool::TEMPORAL_DEFAULT_POOL;
pub use temporal_grab::TemporalGrab;
pub use temporal_match::TemporalMatch;
pub use temporal_max_pad_days::TEMPORAL_MAX_PAD_DAYS;
pub use temporal_recall_outcome::TemporalRecallOutcome;
pub use temporal_rerank_cap::TEMPORAL_RERANK_CAP;
pub use temporal_window_mode::TemporalWindowMode;

#[cfg(test)]
mod tests;
