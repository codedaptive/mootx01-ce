// Corpus+IngestRefusal.swift
//
// Import per-job retry, permanent refusals and the ingest failure test seam
// (overview: Corpus+IngestEnqueue.swift).

import OSLog
import QueueKit

public extension Corpus {

    /// Ingest one drained IMPORT job (chunk + BM25 only) and reply terminal —
    /// the import twin of `ingestOne`, used by the batch-failure
    /// fallback. AT-LEAST-ONCE with the same bounded retry budget, except that a
    /// permanent refusal is replied `.blocked` and recorded on its first attempt.
    internal func ingestOneImportAndReply(job: Job, on queue: QueueKit) async {
        guard let ij = try? IngestJob.from(job: job) else {
            try? await queue.reply(to: job.id, status: .blocked, artifacts: [])
            return
        }
        guard !ij.text.isEmpty else {
            try? await queue.reply(to: job.id, status: .done, artifacts: [])
            return
        }
        for attempt in 1...Self.ingestMaxAttempts {
            do {
                try await ingestBatchImport([(ij.text, ij.sourceID, ij.capturedAt)])
                refusedIngest[ij.sourceID] = nil
                try? await queue.reply(to: job.id, status: .done, artifacts: [])
                return
            } catch {
                if let refusal = error as? CorpusKitError, refusal.isPermanentRefusal {
                    await refuseAndBlock(job: job, sourceID: ij.sourceID, refusal: refusal, on: queue)
                    return
                }
                corpusIngestLog.error(
                    "import ingest attempt \(attempt, privacy: .public)/\(Self.ingestMaxAttempts, privacy: .public) failed for \(ij.sourceID, privacy: .public): \(error, privacy: .public)")
            }
        }
        try? await queue.reply(to: job.id, status: .blocked, artifacts: [])
    }

    /// Reply a job `.blocked` at once and record why: a permanent refusal is not
    /// retried, and the caller reads the record through `ingestRefusedContent()`.
    private func refuseAndBlock(job: Job, sourceID: String, refusal: CorpusKitError, on queue: QueueKit) async {
        recordIngestRefusal(sourceID: sourceID, refusal: refusal)
        try? await queue.reply(to: job.id, status: .blocked, artifacts: [])
    }

    /// Record the refusal without replying so the encode callback can run first.
    internal func recordIngestRefusal(sourceID: String, refusal: CorpusKitError) {
        corpusIngestLog.error(
            "ingest refused permanently for \(sourceID, privacy: .public): \(refusal, privacy: .public); replying blocked")
        refusedIngest[sourceID] = refusal
    }

    /// The queued writes the drain refused permanently, by source ID, each with the
    /// structured refusal (today only `CorpusKitError.counterExhausted`). Each such
    /// job was replied `.blocked` once and is not retried. An entry is removed when
    /// a later ingest of its source succeeds.
    func ingestRefusedContent() -> [String: CorpusKitError] {
        refusedIngest
    }

    // MARK: - Test seam

    /// Arm (or clear) the test-only ingest failure hook. Never called in
    /// production. Reachable in-module for the at-least-once retry tests.
    func _armIngestFailureHook(_ hook: (@Sendable (String) throws -> Void)?) {
        _ingestFailureHook = hook
    }
}
