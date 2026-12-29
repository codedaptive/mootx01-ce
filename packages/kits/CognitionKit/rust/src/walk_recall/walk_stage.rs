//! Which walk-recall stage produced the result.

/// Which escalation stage produced the final result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WalkStage {
    /// Stage 1: ShapedRecall with the "session_hybrid" preset.
    Stage1SessionHybrid,
    /// Stage 2: PreciseRecall with "hamming+text" composition.
    Stage2PreciseHamming,
}
