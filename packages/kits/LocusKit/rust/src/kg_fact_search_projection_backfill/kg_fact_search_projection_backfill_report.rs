/// Per-row counts from one backfill run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KGFactSearchProjectionBackfillReport {
    /// Rows examined (searchProjectionVersion differed from the target version).
    pub scanned: usize,
    /// Rows updated (projection written successfully).
    pub updated: usize,
}
