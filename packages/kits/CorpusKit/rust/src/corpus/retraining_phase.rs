// retraining_phase.rs: `RetrainingPhase`, the phase a basis retrain reports progress in.

/// The phase a basis retrain is in when it reports progress. The wire
/// spelling is `as_str()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetrainingPhase {
    /// The trainable bases are being learned from every document; no
    /// vector rows are written.
    Training,
    /// Every document is being re-embedded into the shadow generation.
    ReEmbedding,
    /// The shadow generation is being published (one storage transaction).
    Publishing,
}
