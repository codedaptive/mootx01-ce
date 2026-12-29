//! commands/retrain_progress.rs — one progress report from the
//! `ssc-facts-backfill` step's basis retrain payment.

/// One retrain report: the phase, the model ids, documents done of total.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetrainProgress {
    /// The retrain's phase name.
    pub phase: String,
    /// The model ids being retrained.
    pub model_id: String,
    /// Documents done.
    pub done: usize,
    /// Documents in all.
    pub total: usize,
}
