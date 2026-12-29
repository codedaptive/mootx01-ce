// RecallPlan: the director's execution plan for one request.

use crate::recall::{GLKRecallMode, RecallWeights};

/// The director's execution plan for a single request. Computed before
/// lane recall runs.
#[derive(Debug, Clone)]
pub struct RecallPlan {
    /// The mode the director resolved to (may differ from request.mode
    /// when fallback degrades the request).
    pub effective_mode: GLKRecallMode,
    /// Candidate retrieval count before scoring.
    ///
    /// Formula: `min(max(limit * 4, 64), 256)`.
    pub frontier_k: usize,
    /// Weights in effect for this plan.
    pub weights: RecallWeights,
}
