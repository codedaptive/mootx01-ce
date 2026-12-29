// pool_reducer/pool_reduce_result.rs — PoolReduceResult, the summary of one reduction run.

// ─── Result type ─────────────────────────────────────────────────────────────

/// Summary of a pool reduction run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoolReduceResult {
    /// Submission files successfully consumed and archived.
    pub consumed: usize,
    /// Submission files quarantined (malformed JSON or version mismatch).
    pub quarantined: usize,
    /// Novel tokens newly merged into the noun set.
    pub nouns_added: usize,
    /// Novel tokens newly merged into the verb set.
    pub verbs_added: usize,
    /// Entries skipped (already table-resident, OTHER tag, or dedup).
    pub skipped: usize,
}
