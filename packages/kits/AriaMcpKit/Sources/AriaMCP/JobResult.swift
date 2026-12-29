// JobResult.swift


/// The payload carried by a completed job.
enum JobResult: Sendable {
    case imported(ImportResult)
    case exported(ExportResult)
}
