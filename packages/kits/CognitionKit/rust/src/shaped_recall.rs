//! ShapedRecall: one parameterized recall recipe, driven by a named RecallShape
//! preset. The preset resolves to a signed-weight vector over the existing fusion,
//! so the engine math is unchanged. It steers which lanes vote, how hard, and how
//! deep the candidate frontier runs.
//!
//! Boundary discipline (B-1/B-2): the recipe holds no substrate state and owns no
//! math. Its substrate touches are the GLK `recall_scored` and `query_signal`
//! verbs. The recipe resolves a name to a shape, runs one recall, and projects the
//! hits.
//!
//! The four ARIA filtering adjectives compose orthogonally. The preset ranks, and the
//! adjective filters through the LocusKit filter chain. The filter arrives
//! separately and is never folded into the shape.
//!
//! Determinism: a preset resolves to a pure value, and the recipe reads no clock.
//! `now` is the caller's clock in epoch milliseconds. What it does depends on the
//! path: `run` and the recall leg of `run_assisted` pass it to GLK `recall_scored`,
//! which uses it (cross-encoder idle release, lane dispatch, fetch-cache window).
//! `run_signal` and the `query_signal` calls in `run_assisted` pass it to GLK
//! `query_signal`, which discards it.

mod assisted_preset_names;
mod assisted_recall_receipt;
mod balanced_union_best_request;
mod run;
mod run_assisted;
mod run_session_hybrid;
mod run_signal;
mod shaped_recall_output;

pub use assisted_preset_names::ASSISTED_PRESET_NAMES;
pub use assisted_recall_receipt::AssistedRecallReceipt;
pub(crate) use balanced_union_best_request::balanced_union_best_request;
pub use run::run;
pub use run_assisted::run_assisted;
pub use run_signal::run_signal;
pub use shaped_recall_output::ShapedRecallOutput;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
