// CorpusContentEngine+QueueEnqueue.swift
//
// Enqueue of content change references, the encode queue depth and the
// live encode frontier (overview: CorpusContentEngine+QueueDrainPass.swift).

import Foundation
import QueueKit

public extension CorpusContentEngine {

    // MARK: - Enqueue

    /// Enqueue one content change reference. Mounts the queue on demand.
    /// `writeInstant` is the instant of the enqueue itself. It feeds only the
    /// submission stamp (`submittedAt`), deterministically; the job carries no
    /// filed date, and the vectors the drain writes are filed at the record's
    /// own `filedAt`.
    func enqueueChange(
        _ change: CorpusContentChange, cursor: String?, writeInstant: Date
    ) async throws {
        try await enqueueChangeBatch([(change, cursor, writeInstant)])
    }

    /// Enqueue many change references in ONE backend transaction (the bulk
    /// twin — reindex backfills use this). Each item's `writeInstant` is the
    /// enqueue instant: it stamps that job's submission HLC and nothing else.
    func enqueueChangeBatch(
        _ items: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)]
    ) async throws {
        guard !items.isEmpty else { return }
        if ingestQueue == nil { try await mountIngestQueue() }
        guard let queue = ingestQueue else { return }

        var jobs: [Job] = []
        jobs.reserveCapacity(items.count)
        for item in items {
            let payload = ContentIndexJob(change: item.change, cursor: item.cursor)
            let submittedAt = try ingestClock.queueStamp(now: item.writeInstant)
            jobs.append(Job(
                id: JobID.generate(),
                streamID: Self.encodeStreamID,
                submittedAt: submittedAt,
                priority: 50,
                payload: try JSONEncoder().encode(payload)))
        }
        // The batch inserts in one transaction that can roll back. A count read
        // inside it is not trusted as a baseline (see `pollIngestDepth`).
        _ = try await withIngestQueueWrite { [jobs] in try await queue.send(batch: jobs) }
    }

    /// The encode drain's outstanding work: (pending, inFlight), stream-scoped.
    /// Public so a host's `onEncoded` rider can tell the last batch of a
    /// burst (nothing pending behind it) from the ones before it.
    func ingestQueueDepth() async throws -> (pending: Int, inFlight: Int) {
        guard let queue = ingestQueue else { return (0, 0) }
        let pending = try await queue.pendingCount(stream: Self.encodeStreamID)
        let inFlight = try await queue.inFlightCount(stream: Self.encodeStreamID)
        return (pending, inFlight)
    }

    /// The content IDs that already have a pending or claimed UPSERT job on the
    /// encode stream. A producer subtracts this set from what it is about to
    /// enqueue so a drawer is never queued twice while its first job is still
    /// owed. Non-claiming. The queue keeps the item identity inside the job
    /// payload (no key column), so this decodes the live frontier once: cost is
    /// the size of the pending plus claimed jobs, which is why it is read once
    /// per sweep and not once per enqueue. Mounts the queue on demand, as an
    /// enqueue does. Empty when the backend keeps no shared frontier.
    func liveEncodeContentIDs() async throws -> Set<String> {
        if ingestQueue == nil { try await mountIngestQueue() }
        guard let queue = ingestQueue else { return [] }
        var ids = Set<String>()
        let decoder = JSONDecoder()
        for job in try await queue.liveJobs(stream: Self.encodeStreamID) {
            guard let payload = try? decoder.decode(ContentIndexJob.self, from: job.payload),
                  payload.kind == .upsert else { continue }
            ids.insert(payload.contentID)
        }
        return ids
    }
}
