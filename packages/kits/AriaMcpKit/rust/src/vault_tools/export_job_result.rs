/// Outcome of a completed vault export.
#[derive(Debug, Clone)]
pub struct ExportJobResult {
    /// Note count at export time.
    pub note_count: usize,
    /// The export manifest's ISO8601 `exportedAt` after the job: the merge's
    /// stamp, or, for a legacy manifest (no `version`), that manifest's own
    /// value, which the export leaves unchanged.
    pub exported_at: String,
}
