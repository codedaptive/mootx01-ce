// corpus_counts_upgrade_action.rs: the `CorpusCountsUpgradeAction` enum.

/// Proposed or committed mutation status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CorpusCountsUpgradeAction {
    /// Eligible during read-only inspection.
    WouldDelete,
    /// Exact counts row deleted in the committed transaction.
    Deleted,
    /// No mutation for this row.
    Unchanged,
}
