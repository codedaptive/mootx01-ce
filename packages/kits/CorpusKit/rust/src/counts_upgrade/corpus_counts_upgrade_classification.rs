// corpus_counts_upgrade_classification.rs: the `CorpusCountsUpgradeClassification` enum.

/// Ownership evidence for an upgrade candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CorpusCountsUpgradeClassification {
    /// Complete stock retired RI frame.
    OwnedRetiredRI,
    /// Complete stock retired LSA frame.
    OwnedRetiredLSA,
    /// Not proven eligible for deletion.
    Preserved,
    /// Proven retired frame with live references.
    Mixed,
}
