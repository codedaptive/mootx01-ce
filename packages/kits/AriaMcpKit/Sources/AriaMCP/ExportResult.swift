// ExportResult.swift


/// Outcome of a completed vault export: note count and the export
/// manifest's ISO8601 `exportedAt` after the job.
struct ExportResult: Sendable {
    let noteCount: Int
    /// The export manifest's `exportedAt` after the job: the merge's stamp,
    /// or, for a legacy manifest (no `version`), that manifest's own value,
    /// which the export leaves unchanged.
    let exportedAt: String
}
