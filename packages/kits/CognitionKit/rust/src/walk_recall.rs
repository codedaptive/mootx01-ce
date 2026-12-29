//! WalkRecall: escalation-ladder recall recipe.
//!
//! Runs cheap-first stages and stops at the first stage that yields a confident
//! result.
//!
//! # Stage order (cascade study § 5)
//!
//! - Stage 1: ShapedRecall with the `"session_hybrid"` preset, pool 20. Cheap and
//!   recency-aware. Covers the common "I just filed this" query class.
//! - Stage 2: `run_precise_recall` with `"hamming+text"` composition. A conservative
//!   choice that covers factual and paraphrase-leaning queries.
//!
//! # Stop criterion
//!
//! Stage 1 is confident when `topGap ≥ STOP_THRESHOLD` (0.25). See `is_confident`.
//!
//! # Federation status
//!
//! Only the local scope is implemented. Federation tiers are not exercised; only
//! the local estate is read (COGNITIONKIT_SPEC § 4.11).
//!
//! # Boundary discipline (B-1/B-2)
//!
//! This recipe holds no substrate state and owns no math. Its only substrate
//! touches are at most two sequential GLK recall calls, one per stage. It only
//! sequences.

mod is_confident;
mod run;
mod stage1_pool;
mod stage1_preset;
mod stage2_composition;
mod stop_threshold;
mod walk_recall_outcome;
mod walk_stage;

pub use is_confident::is_confident;
pub use run::run;
pub use stage1_pool::STAGE1_POOL;
pub use stage1_preset::STAGE1_PRESET;
pub use stage2_composition::STAGE2_COMPOSITION;
pub use stop_threshold::STOP_THRESHOLD;
pub use walk_recall_outcome::WalkRecallOutcome;
pub use walk_stage::WalkStage;

#[cfg(test)]
mod tests;
