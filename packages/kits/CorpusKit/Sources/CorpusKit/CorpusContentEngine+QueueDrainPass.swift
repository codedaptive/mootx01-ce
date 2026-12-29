// CorpusContentEngine+QueueDrainPass.swift
//
// The content-reference encode pipeline.
//
// The engine owns its encode queue, drain worker, and lease: the shared
// per-estate queue.sqlite, the "encode" stream, and single-drainer lease
// discipline. The job payload is a `ContentIndexJob`: a Drawer CHANGE
// REFERENCE (id/revision/digest/cursor). The drain worker resolves the
// CURRENT text by ID from the engine's `CorpusContentSource` at work time.
// Verbatim content never rides the queue.
//
// Stale handling: a job whose (revision, digest) no longer matches the
// current record is DROPPED as done — the newer revision has (or will
// have) its own job, so retrying the stale one is pointless and retrying
// could never succeed.
//
// Busy handling: a busy or locked store (another connection holds the
// SQLite write lock — a bulk import writing its batches) is not a job
// failure. The job is returned to the pending frontier, costs none of its
// attempt budget, and the worker pauses with a bounded doubling backoff
// (`contentDrainBusyBackoffInitial` .. `contentDrainBusyBackoffMax`) before
// claiming again. Later jobs for the same content in the same batch wait
// behind it so per-content order holds. A busy store anywhere else in a pass
// (source reads, the batch writes, the queue reply) hands every still-claimed
// job of the pass back the same way.
//
// A permanent refusal (`CorpusKitError.isPermanentRefusal`) is not retried: the
// job is replied `.blocked` on its first attempt and the engine keeps the
// refusal beside the content ID (`ingestRefusedContent()`).
//
// Every other failure the drain can attribute to one job retries in place up
// to `contentIngestMaxAttempts`, then replies `.blocked` so the queue never
// wedges (AT-LEAST-ONCE; `processJob` is idempotent on checkpoints).
// `.blocked` is terminal in the queue: nothing re-drives that job. The engine
// remembers the content ID (`ingestBlockedOwed()`) so the drain status can
// report the record as owed until it is indexed — by an explicit reindex
// sweep, which re-enqueues every record the index state does not cover.

import Foundation
import OSLog
import QueueKit

public extension CorpusContentEngine {

    struct ContentDrainPass: Sendable {
        let claimed: Int
        let deferredBusy: Int
        let settleSkippedAt: Date?
    }

    @discardableResult
    func drainContentQueueOnce() async throws -> Int {
        do {
            let pass = try await drainContentPassOnce()
            return pass.claimed - pass.deferredBusy
        } catch where Self.isStoreBusy(error) {
            return 0
        }
    }

    internal func drainContentPassOnce(
        settleGate: (any QueueClaimGate)? = nil
    ) async throws -> ContentDrainPass {
        guard let queue = ingestQueue else {
            return ContentDrainPass(claimed: 0, deferredBusy: 0, settleSkippedAt: nil)
        }
        let claimed: [(job: Job, sessionID: SessionID)]
        // Read in the calling task, where the test seam's task-local is bound.
        let limit = Self.contentDrainClaimLimitInForce
        do {
            // A claim can retire malformed queue rows inside its transaction,
            // even when it returns no jobs, and roll that back on a later failure.
            claimed = try await withIngestQueueWrite {
                try await queue.drain(stream: Self.encodeStreamID, limit: limit)
            }
        } catch {
            // A busy claim invalidates every earlier tick, as a busy pass does.
            if Self.isStoreBusy(error) { noteIngestDrainBusyFailure() }
            throw error
        }
        guard !claimed.isEmpty else {
            return ContentDrainPass(claimed: 0, deferredBusy: 0, settleSkippedAt: nil)
        }
        do {
            return try await drainClaimedBatch(queue: queue, claimed: claimed, settleGate: settleGate)
        } catch {
            guard Self.isStoreBusy(error) else { throw error }
            // Preparation and earlier phases may have ticked before a late
            // write failed busy. None of those ticks can re-arm a later wait.
            noteIngestDrainBusyFailure()
            // The pass could not finish because the store was busy: none of
            // these jobs failed. Jobs the pass already replied are "done" and
            // stay so (release moves only still-claimed rows); the rest return
            // to pending and are re-driven idempotently.
            do { try await queue.releaseJobs(claimed.map { $0.0.id }) }
            catch let releaseError {
                contentEngineLog.error(
                    "content drain: could not release \(claimed.count) claimed job(s) after a busy store: \(releaseError, privacy: .public)")
            }
            throw error
        }
    }
}
