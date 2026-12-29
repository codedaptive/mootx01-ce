/// Per-project ingest result.
pub struct IngestResult {
    /// Files written to the estate. Every one is a new row: a file with no
    /// id, an unknown id, or a changed body all file fresh. Nothing is replaced.
    pub filed: usize,
    /// Files whose front-matter id matched an unchanged estate row; the file
    /// was removed and the row left alone.
    pub matched: usize,
    /// `MEMORY.md` indexes that `regenerate_memory_index` wrote at disable
    /// (marked `moot_generated_index: true`, no estate id); the file was
    /// removed and nothing was filed, because the estate never held it.
    pub discarded_indexes: usize,
    pub removed: usize,
    pub skipped: usize,
    pub skip_reasons: Vec<String>,
}
