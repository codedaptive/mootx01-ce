//! The walk-recall outcome type.

use crate::precise_recall::PreciseMatch;

use super::WalkStage;

/// The outcome of a walk-recall run.
#[derive(Debug, Clone)]
pub struct WalkRecallOutcome {
    /// The matches, in the stage's rank order.
    pub matches: Vec<PreciseMatch>,
    /// Which stage produced the final result.
    pub stage: WalkStage,
    /// Whether the ladder stopped early (Stage 1 was confident) or
    /// escalated to Stage 2 (Stage 1 was not confident enough).
    pub stopped_early: bool,
}
