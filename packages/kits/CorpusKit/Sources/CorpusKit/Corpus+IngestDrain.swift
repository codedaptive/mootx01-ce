// Corpus+IngestDrain.swift
//
// One drain of the Corpus encode stream (overview: Corpus+IngestEnqueue.swift).

import Foundation
import OSLog
import QueueKit

public extension Corpus {

    // MARK: - Drain (internal — drivable by tests)

    /// Drain the ingest queue once: claim up to `ingestDrainClaimLimit` currently-available
    /// encode jobs, process the batch, invoke the installed `onEncoded` callback
    /// for decodable IDs with the encode-end instant (read once from `drainClock`
    /// after the batch ingests, only when the callback fires), then attempt
    /// terminal replies.
    ///
    /// Uses the stream-scoped `drain(stream: .encode)` so it never claims
    /// jobs from other streams that share the queue.sqlite.
    /// Returns the number of jobs in the pass. Reachable for tests to drive the
    /// drain deterministically.
    @discardableResult
    func drainIngestQueueOnce() async throws -> Int {
        guard let queue = ingestQueue else { return 0 }
        // Stream-scoped drain: claim only encode jobs.
        let batch = try await queue.drain(stream: Self.encodeStreamID, limit: Self.ingestDrainClaimLimit)
        guard !batch.isEmpty else { return 0 }

        // Single-pass claim tags the whole batch with ONE session; capture it so
        // the fast path can retire the whole batch in one reply(session:) call.
        let batchSession = batch[0].sessionID

        // Enter deferred-index mode for this burst (idempotent across passes): the
        // batch's vector writes append to the resident array but defer the index
        // rebuild to publishVectorIndex(), called once when the burst drains to
        // empty (the loop) or at the awaitIngestDrain barrier — O(N), not O(N²).
        try await beginDeferredVectorIndex()

        let jobs = batch.map { $0.0 }
        var replies: [(job: Job, status: ObservationStatus)] = []
        var sessionJobs: [Job] = []
        if _ingestFailureHook == nil {
            (replies, sessionJobs) = await ingestBatchForDrain(jobs: jobs)
        } else {
            // Serial path: test failure-injection active. Exercises the
            // bounded at-least-once retry per job.
            for job in jobs {
                replies.append((job, await ingestOne(job: job)))
            }
        }

        // Hand every decoded sourceID and the encode-end instant to the installed
        // callback before any terminal reply can release the drain barrier.
        // CorpusKit does not reach into LocusKit itself.
        if let onEncoded {
            let sourceIDs: [String] = jobs.compactMap { try? IngestJob.from(job: $0).sourceID }
            if !sourceIDs.isEmpty { await onEncoded(sourceIDs, drainClock()) }
        }
        // Reply failures do not spend ingest attempts. A job left "cur" can be
        // reclaimed; a following session-wide reply may also complete it.
        for (job, status) in replies {
            try? await queue.reply(to: job.id, status: status, artifacts: [])
        }
        guard !sessionJobs.isEmpty else { return batch.count }
        do {
            // Individual replies for undecodable and empty jobs are attempted
            // before session-wide completion of the successfully ingested jobs.
            let completed = try await queue.reply(session: batchSession, status: .done)
            if completed == 0 {
                let completions = sessionJobs.map {
                    (jobID: $0.id, status: ObservationStatus.done)
                }
                _ = try? await queue.reply(batch: completions)
            }
        } catch {
            corpusIngestLog.error(
                "ingestBatch failed: \(error, privacy: .public) — falling back to per-job ingest")
            for job in sessionJobs {
                let status = await ingestOne(job: job)
                try? await queue.reply(to: job.id, status: status, artifacts: [])
            }
        }
        return batch.count
    }

    // MARK: - Internals

    /// Decode and ingest a batch without replying. Return per-job outcomes first
    /// (blocked before empty-text done), plus jobs eligible for session completion.
    private func ingestBatchForDrain(jobs: [Job]) async -> (
        replies: [(job: Job, status: ObservationStatus)], sessionJobs: [Job]
    ) {
        var items: [(text: String, sourceID: String, now: Date)] = []
        var itemJobs: [Job] = []
        var replies: [(job: Job, status: ObservationStatus)] = []
        var emptyJobs: [Job] = []
        items.reserveCapacity(jobs.count)
        itemJobs.reserveCapacity(jobs.count)
        for job in jobs {
            guard let ij = try? IngestJob.from(job: job) else {
                // Undecodable is permanent → blocked (no retry budget spent).
                replies.append((job, .blocked))
                continue
            }
            guard !ij.text.isEmpty else {
                emptyJobs.append(job)
                continue
            }
            items.append((ij.text, ij.sourceID, ij.capturedAt))
            itemJobs.append(job)
        }
        replies += emptyJobs.map { ($0, ObservationStatus.done) }
        guard !items.isEmpty else { return (replies, []) }
        do {
            try await ingestBatch(items)
            for item in items { refusedIngest[item.sourceID] = nil }
            return (replies, itemJobs)
        } catch {
            // Batch failure uses each job's own retry budget and terminal status;
            // no session-wide done can overwrite a permanent refusal.
            corpusIngestLog.error(
                "ingestBatch failed: \(error, privacy: .public) — falling back to per-job ingest")
            for job in itemJobs {
                replies.append((job, await ingestOne(job: job)))
            }
            return (replies, [])
        }
    }
}
