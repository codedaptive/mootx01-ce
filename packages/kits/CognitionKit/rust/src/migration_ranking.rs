//! The deterministic decision core of MigrationBenchmark.
//!
//! Every function here is a pure function of its inputs: no estate, no branch
//! handles, no UUIDs, no clock. The orchestration (`migration_orchestration`) and
//! the live substrate (`migration_live`) do the estate I/O. The orchestration
//! delegates the duplicate-plan guard, the lost-concept union, the C-13 gate and
//! the survivor ranking to these functions.
//!
//! Determinism: `combined_score = recall_overlap * mean_reciprocal_rank` lies in
//! [0, 1] for benchmark inputs, so it is never NaN, and the `partial_cmp` in
//! `rank` never sees an incomparable pair. The tie-break on `name` makes the
//! order total.

mod disqualified_core;
mod first_duplicate;
mod lost_concepts;
mod partition_origin;
mod plan_outcome;
mod rank;
mod ranked_plan;
mod ranking_result;

pub use disqualified_core::DisqualifiedCore;
pub use first_duplicate::first_duplicate;
pub use lost_concepts::lost_concepts;
pub use partition_origin::partition_origin;
pub use plan_outcome::PlanOutcome;
pub use rank::rank;
pub use ranked_plan::RankedPlan;
pub use ranking_result::RankingResult;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
