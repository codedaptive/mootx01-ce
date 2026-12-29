// CorpusContentEngine+QueueClaimedBatch.swift
//
// Process one claimed content batch: index, commit, reply, release
// (overview: CorpusContentEngine+QueueDrainPass.swift).

import Foundation
import QueueKit

public extension CorpusContentEngine {

    internal func drainClaimedBatch(
        queue: QueueKit, claimed: [(job: Job, sessionID: SessionID)],
        settleGate: (any QueueClaimGate)?
    ) async throws -> ContentDrainPass {
        let jobs = claimed.map { $0.0 }

        // One resident-index rebuild per burst.
        try await beginDeferredVectorIndex()

        // Delegate the indexing pipeline to the engine (which owns the
        // stores). Returns pre-assembled completions, checkpoints, countsUpdates,
        // encodedIDs, and the batchNow used for the commit timestamp.
        let result = try await drainIndexBatch(jobs)
        // Batch phases are progress only for a batch that completed work. A
        // pass whose every job was busy-deferred or held behind one commits
        // nothing; ticking its phases would re-arm `awaitIngestDrain` on every
        // busy retry (SPEC B-31).
        let phaseProgress: UInt64 = result.completions.isEmpty ? 0 : 1
        noteIngestDrainProgress(phaseProgress)

        // Batch-boundary last write: maintained counts and the checkpoints
        // proving those folds commit atomically. It MUST precede terminal queue
        // completion so any failure leaves recoverable content references.
        do {
            try await commitQueueBatch(
                checkpoints: result.checkpoints,
                countsUpdates: result.countsUpdates,
                now: result.batchNow)
        } catch {
            do { try await publishVectorIndex() }
            catch let publicationError {
                throw CorpusKitError.storeUnavailable(
                    "\(error); resident-index publication after queue commit failure: "
                    + "\(publicationError)")
            }
            throw error
        }
        noteIngestDrainProgress(phaseProgress)
        // Post-encode coordination fires BEFORE the terminal queue reply so
        // the callback's work is covered by drain-completion accounting:
        // `awaitIngestDrain` requires a committed empty frontier, and jobs stay
        // in-flight until the reply below commits. GLK wires room rollup AND
        // drain-stage distillation into this callback; this ordering is what makes
        // "a fully drained estate is a fully distilled estate" a real
        // barrier instead of a race. The callback is non-throwing; a hung
        // callback is bounded by the same lease-reclaim discipline that
        // covers a hung encode.
        if !result.encodedIDs.isEmpty, let callback = onEncoded {
            // claimed[0].1 is the session that tagged this drain unit's batch
            // claim — one session per unit, so it brackets the unit end-to-end
            // (A2 encode-completion marker input). The encode-end instant is
            // read here, once, after the batch commits; result.batchNow stays
            // the stamp for every row the batch wrote (S-521).
            await callback(result.encodedIDs, claimed[0].1.rawValue, drainClock())
        }
        noteIngestDrainProgress(phaseProgress)
        let settleSkippedAt: Date?
        if await DrainClaimGate.refuses(settleGate) {
            settleSkippedAt = result.batchNow
        } else {
            try await settleYoungBasisIfGrown(now: result.batchNow, requireIdleInFlight: false)
            settleSkippedAt = nil
        }
        noteIngestDrainProgress(phaseProgress)
        do {
            try await replyCommittedContentJobs(queue: queue, completions: result.completions)
        } catch {
            do { try await publishVectorIndex() }
            catch let publicationError {
                throw CorpusKitError.storeUnavailable(
                    "content reply batch failed: \(error); resident-index publication failed: "
                    + "\(publicationError)")
            }
            throw error
        }
        // Hand the busy-deferred jobs back only now, after the batch's own
        // replies landed: a failure above leaves them claimed like the rest of
        // the batch, and `drainContentPassOnce` releases the whole batch.
        if !result.deferredBusy.isEmpty {
            try await queue.releaseJobs(result.deferredBusy)
        }
        return ContentDrainPass(
            claimed: jobs.count, deferredBusy: result.deferredBusy.count, settleSkippedAt: settleSkippedAt)
    }

    /// PersistenceKit's batch default commits each job in its own transaction and
    /// stops at the first failure. Reply one job per call, in that order, so each
    /// commit is its own engine queue write: a poll without a committed reader can
    /// then trust a count read between two replies, as the Rust port's per-job
    /// brackets allow. A reply is never itself progress; only the committed
    /// outstanding count it lowers is.
    private func replyCommittedContentJobs(
        queue: QueueKit, completions: [(jobID: JobID, status: ObservationStatus)]
    ) async throws {
        for completion in completions {
            _ = try await withIngestQueueWrite { try await queue.reply(batch: [completion]) }
        }
    }
}
