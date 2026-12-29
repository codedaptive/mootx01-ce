// corpus_counts_upgrade_report.rs: the `CorpusCountsUpgradeReport` type.

use super::CorpusCountsUpgradeObservation;

/// Read-only summary, or the committed result of a retired-count deletion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusCountsUpgradeReport {
    /// Every raw counts row, ordered by its UTF-8 generation key.
    pub observations: Vec<CorpusCountsUpgradeObservation>,
}
