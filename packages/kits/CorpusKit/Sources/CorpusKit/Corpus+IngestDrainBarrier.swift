// Corpus+IngestDrainBarrier.swift
//
// Teardown, the drain barrier and the depth probes of the Corpus ingest
// queue (overview: Corpus+IngestEnqueue.swift).

import QueueKit

public extension Corpus {

    func dropIngestQueue() async {
        ingestDrainWorker?.cancel()
        importDrainWorker?.cancel()
        await rebuildDuty?.stop()
        rebuildDuty = nil
        _ = await ingestDrainWorker?.value
        _ = await importDrainWorker?.value
        ingestDrainWorker = nil
        importDrainWorker = nil
        drainLease?.release()
        drainLease = nil
        importDrainLease?.release()
        importDrainLease = nil
        ingestQueue = nil
        importQueue = nil
    }

    /// Block until the corpus's ingest queue has fully drained — every enqueued
    /// encode job processed and replied — then return. A batch's installed
    /// `onEncoded` callback runs in the process draining it before terminal replies.
    /// Returns promptly on an empty queue and immediately when no queue is mounted.
    /// Successful ingests are searchable after the resident index is published;
    /// blocked jobs need not have been ingested.
    ///
    /// - Parameter timeout: Upper bound on the wait WITHOUT observed progress,
    ///   not on the total wait. QueueKit's drain barrier restarts the window
    ///   only when the encode stream's outstanding count (pending + in-flight)
    ///   falls below the lowest value seen during this wait. The parallel fast
    ///   path replies a whole batch at once, so a batch whose ingest outlasts
    ///   the window times out while it is still working; this waiter has no
    ///   per-job progress signal (SPEC B-31). Defaults to 30 s.
    /// - Throws: `CorpusKitError.drainTimeout` if the outstanding count reaches
    ///   no new low within `timeout`. Any other queue error is rethrown
    ///   unchanged.
    func awaitIngestDrain(timeout: Duration = .seconds(30)) async throws {
        guard let queue = ingestQueue else { return }
        // Stream-scoped barrier: OBSERVE only the ENCODE stream's frontiers
        // (pending + in-flight), never claiming. The shared per-estate queue.sqlite
        // also carries dreaming and signal jobs this encode drainer never
        // processes; a GLOBAL awaitDrain would block on them forever. The claim
        // (drain(stream:)) and the barrier must scope to the SAME stream.
        do {
            try await queue.awaitDrain(stream: Self.encodeStreamID, timeout: timeout)
        } catch {
            throw CorpusKitError.drainAwait(error)
        }
        // Every enqueued job is now ingested (vectors appended under the deferred
        // window). Publish the resident index once so the writes are searchable
        // before this barrier returns — the bulk caller's searchability contract.
        try await publishVectorIndex()
    }

    // MARK: - Depth (read-only status probe)

    /// The corpus ingest drain's outstanding work, as a point-in-time snapshot
    /// for status reporting. Returns `(pending, inFlight)`: `pending` is jobs
    /// submitted but not yet claimed (encode stream only), `inFlight` is jobs
    /// claimed and mid-encode (encode stream in "cur"). Their sum is the encode
    /// work the drain has left; both zero means the drain is idle — everything
    /// enqueued has been encoded and replied.
    ///
    /// Read-only: observes the encode-stream frontiers only, never claims.
    /// Returns `(0, 0)` when no queue is mounted.
    func ingestQueueDepth() async throws -> (pending: Int, inFlight: Int) {
        guard let queue = ingestQueue else { return (0, 0) }
        // Use stream-scoped pending count — counts only encode jobs.
        let pending = try await queue.pendingCount(stream: Self.encodeStreamID)
        // Stream-scoped in-flight count. The shared queue.sqlite carries a second
        // live stream ("import"); an unscoped count would report the encode drain
        // as busy while only import jobs are mid-ingest, so the count is scoped
        // to the encode stream.
        let inFlight = try await queue.inFlightCount(stream: Self.encodeStreamID)
        return (pending, inFlight)
    }

    /// The bulk-IMPORT drain's outstanding work — the import-stream twin of
    /// `ingestQueueDepth`. `(pending, inFlight)` scoped to the `"import"` stream
    /// only (both counts are stream-scoped aggregates, so a concurrent live capture's
    /// encode job never inflates the import probe). Both zero means every enqueued
    /// import job has been chunk+BM25-ingested and replied. Read-only; safe to
    /// poll while the import worker runs.
    func importQueueDepth() async throws -> (pending: Int, inFlight: Int) {
        guard let queue = ingestQueue else { return (0, 0) }
        let pending = try await queue.pendingCount(stream: Self.importStreamID)
        let inFlight = try await queue.inFlightCount(stream: Self.importStreamID)
        return (pending, inFlight)
    }
}
