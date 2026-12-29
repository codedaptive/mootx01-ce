// dreaming_cycle/corpus_growth_probe.rs
//
// The `CorpusGrowthProbe` trait.

use super::DreamingError;

// ─── Corpus growth probe (auto-reindex) ─────────────────────────────────────

/// Vocabulary-growth-and-retrain seam for the auto-reindex step.
///
/// Distributional embedding providers (RI / LSA) freeze their
/// vocabulary at training time. Terms ingested after the last retrain are
/// OOV and produce zero-vectors, silently missing novel content in dense
/// recall. The daemon calls this trait after each cycle to measure VOCABULARY
/// growth and fire a retrain when the growth trigger is crossed.
pub trait CorpusGrowthProbe {
    /// Maintain scoped bases before the independent vocabulary-drift gate.
    /// `Ok(false)` means incomplete (degraded); `Err` means the operation failed.
    /// The default is a completed no-op. Time comes from the caller.
    fn maintain_scoped_basis(&mut self, _now_epoch_secs: f64) -> Result<bool, DreamingError> { Ok(true) }

    /// Read the maintained vocabulary anchor; unwired estates return `Ok(0)`.
    /// A read error is reported as `auto_reindex_error` without changing baseline.
    fn vocab_anchor(&self) -> Result<i64, DreamingError>;

    /// Retrain at the caller's timestamp. `Ok(true)` alone advances the baseline;
    /// `Ok(false)` reports degraded and `Err` reports error, both retryable.
    fn reindex(&mut self, now_epoch_secs: f64) -> Result<bool, DreamingError>;
}
