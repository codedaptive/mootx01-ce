// corpus_retraining_progress.rs: `CorpusRetrainingProgress`, one progress report from a basis retrain.

use super::*;

/// One progress report from a basis retrain (`reindex_with_budget_reporting`):
/// the phase, the model ids being retrained (comma-joined, in slot order),
/// and documents done of total. Reported once when training starts, once per
/// re-embed batch, and once before publish; never more often than once per
/// batch. A retrain on a large estate runs for hours, which is why progress
/// is reported at each step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusRetrainingProgress {
    pub phase: RetrainingPhase,
    pub model_id: String,
    pub done: usize,
    pub total: usize,
}
