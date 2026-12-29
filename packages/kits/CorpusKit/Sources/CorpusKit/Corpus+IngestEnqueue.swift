// Corpus+IngestEnqueue.swift
//
// The Corpus-owned ingest pipeline: queue + drain worker + bounded worker pool.
//
// CorpusKit is a standalone database substrate. A Corpus queues, drains, and
// encodes its own content with no orchestrator: `enqueueIngest` puts an
// IngestJob on the corpus's dedicated encode stream, and a foreground drain
// worker pulls every currently-available job each pass and ingests the whole
// batch via `ingestBatch` (cross-document parallel compute, serial batched
// writes — the bounded worker pool). Any consumer gets multi-core encode, with or
// without GeniusLocusKit, which is orchestration only.
//
// The encode queue is the shared per-estate encrypted queue: a PersistenceKitBackend
// over `queue.sqlite` beside the estate (derived via
// `EstateConfiguration.queueSibling("queue.sqlite")`). The encode stream is isolated by
// `stream_id = "encode"`, so a dreaming drainer can share the same queue.sqlite without
// claiming encode jobs (one per-estate queue, per-(estate, stream) drainers). The drain
// lease is the QueueKit DrainLease, keyed on `stream = "encode"`.
//
// Bulk enqueue (`enqueueIngestBatch`) wraps all inserts in ONE transaction via the
// overridden `writeBatch` on `PersistenceKitBackend`. The drain's fast completion path
// retires the whole batch in one `reply(session:)` → `completeSession` update, not N
// per-job replies. Both are kept on the encrypted SQLite backend.

import Foundation
import QueueKit

public extension Corpus {

    /// Set (or clear) the `onEncoded` coordination callback. An actor's property
    /// cannot be assigned from outside the actor, so the orchestrator
    /// (GeniusLocusKit) installs the room-rollup callback through this isolated
    /// setter. The callback's second argument is the encode-end instant, read
    /// once per drain pass from `drainClock` (S-521).
    func setOnEncoded(_ callback: (@Sendable ([String], Date) async -> Void)?) {
        onEncoded = callback
    }

    // MARK: - Enqueue / await

    /// Enqueue text for asynchronous ingest onto the corpus's encode stream.
    ///
    /// Mounts the queue on demand if it is absent. Empty text is skipped (nothing
    /// to encode). The drain worker picks the job up near-realtime and ingests it
    /// via the parallel `ingestBatch`. `sourceID` is the stable source handle
    /// (drawer id in the GLK context) so BM25/vector hits hydrate back to it;
    /// `now` is the capture instant (used as the deterministic vector filing
    /// timestamp, reproducing capture time rather than the later drain time).
    ///
    /// Jobs are stamped with `stream_id = "encode"` so the drain worker can
    /// claim only the encode stream without disturbing other streams that share
    /// the same queue.sqlite.
    ///
    /// - Parameters:
    ///   - text: The verbatim text to encode.
    ///   - sourceID: Stable identifier for the source document.
    ///   - now: The capture instant; never call `Date()` in the engine.
    /// - Throws: A queue send/schema error, or `CorpusKitError.counterExhausted`
    ///   when the estate queue clock has no successor stamp.
    func enqueueIngest(_ text: String, sourceID: String, now: Date) async throws {
        guard !text.isEmpty else { return }
        if ingestQueue == nil { try await mountIngestQueue() }
        guard let queue = ingestQueue else { return }

        let job = IngestJob(sourceID: sourceID, text: text, capturedAt: now)
        // The estate queue clock sequences both openers' submissions, independent
        // of the chunk sequence, using only caller-supplied capture instants.
        let submittedAt = try ingestClock.queueStamp(now: now)
        let queueJob = try job.toJob(streamID: Self.encodeStreamID, submittedAt: submittedAt)
        try await queue.send(queueJob)
    }

    /// Enqueue many ingest jobs in one pass — the bulk twin of `enqueueIngest`,
    /// for the post-import reindex. Stamps each on the estate's queue HLC in
    /// sequence (deterministic) and hands the whole batch to `send(batch:)` so the
    /// PersistenceKit backend wraps all inserts in ONE transaction instead of N
    /// autocommits — the per-job autocommit was the last full-core bottleneck of a
    /// bulk import on the encrypted SQLite backend. Empty-text items are skipped.
    /// The caller chunks the input so the single transaction window stays bounded
    /// against concurrent live captures.
    func enqueueIngestBatch(_ items: [(text: String, sourceID: String, now: Date)]) async throws {
        guard !items.isEmpty else { return }
        if ingestQueue == nil { try await mountIngestQueue() }
        guard let queue = ingestQueue else { return }

        var jobs: [Job] = []
        jobs.reserveCapacity(items.count)
        for item in items where !item.text.isEmpty {
            let job = IngestJob(sourceID: item.sourceID, text: item.text, capturedAt: item.now)
            let submittedAt = try ingestClock.queueStamp(now: item.now)
            jobs.append(try job.toJob(streamID: Self.encodeStreamID, submittedAt: submittedAt))
        }
        // writeBatch on PersistenceKitBackend wraps all inserts in ONE transaction,
        // overriding the default per-job loop.
        _ = try await queue.send(batch: jobs)
    }

    /// Enqueue many BULK-IMPORT jobs in one pass — the import twin of
    /// `enqueueIngestBatch`. Identical durable job rows on the SAME queue.sqlite,
    /// tagged with the `"import"` stream so ONLY the discrete import drain worker
    /// claims them (chunk + BM25, no embed/train — the import cycle retrains +
    /// embeds once at the end). Cold-start safe: a crash mid-import leaves durable
    /// rows the import worker reclaims and resumes on remount.
    func enqueueIngestBatchImport(_ items: [(text: String, sourceID: String, now: Date)]) async throws {
        guard !items.isEmpty else { return }
        if ingestQueue == nil { try await mountIngestQueue() }
        guard let queue = ingestQueue else { return }

        var jobs: [Job] = []
        jobs.reserveCapacity(items.count)
        for item in items where !item.text.isEmpty {
            let job = IngestJob(sourceID: item.sourceID, text: item.text, capturedAt: item.now)
            let submittedAt = try ingestClock.queueStamp(now: item.now)
            jobs.append(try job.toJob(streamID: Self.importStreamID, submittedAt: submittedAt))
        }
        _ = try await queue.send(batch: jobs)
    }
}
