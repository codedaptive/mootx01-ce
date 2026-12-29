// Corpus+IngestDrainPass.swift
//
// One pass of the Corpus encode drain loop and the serial per-job ingest
// (overview: Corpus+IngestEnqueue.swift).

import Foundation
import OSLog
import QueueKit

public extension Corpus {

    /// One pass of the foreground drain loop for the corpus's ingest queue.
    ///
    /// The pass asks the claim gate at its start and again right before its
    /// claim; a no at either point takes the refused pass
    /// (`DrainClaimGate.refusedPass`): nothing claimed or published, the lease
    /// released. Between the two asks comes the lease bookkeeping; after them,
    /// the whole available encode batch (`drainIngestQueueOnce`), then the
    /// deferred resident-index publish once a burst has drained to empty.
    /// Returns the updated bookkeeping and how long the worker sleeps before
    /// the next pass: nothing while a burst is still draining, the standby
    /// interval while another process holds the lease, the gate retry pause
    /// after a refusal, the poll cadence otherwise. The short idle cadence is the
    /// near-realtime latency floor; long enough that an idle corpus does not
    /// spin a core. The worker task holds `self` only for the pass (see
    /// `mountIngestQueue`); cancelled in `dropIngestQueue`.
    internal func ingestDrainPass(_ input: DrainLoopState) async -> (state: DrainLoopState, pause: Duration) {
        if await DrainClaimGate.refuses(claimGate) {
            return DrainClaimGate.refusedPass(input, lease: drainLease)
        }
        var state = input
        if let lease = drainLease {
            let now = Date()
            let refreshDue = state.heldLeaseAt.map {
                now.timeIntervalSince($0) >= DrainLease.heartbeatInterval
            } ?? true
            if refreshDue {
                let entering = DrainLoopState.enteredHolding(state, now: now)
                if lease.tryAcquire(now: now) {
                    state.heldLeaseAt = now
                    // Crash recovery: reclaim orphaned "cur" jobs each time this
                    // drainer enters the holding state (see
                    // `DrainLoopState.enteredHolding`). tryAcquire succeeds only
                    // when the prior holder is dead or absent; reclaimInFlight
                    // resets its stale "cur" rows to "new" so the drain
                    // re-drives them — the encode stream's AT-LEAST-ONCE
                    // guarantee after a drainer crash.
                    if entering, let queue = ingestQueue {
                        do {
                            let n = try await queue.reclaimInFlight(stream: Self.encodeStreamID)
                            if n > 0 {
                                corpusIngestLog.info(
                                    "encode drain lease acquired: reclaimed \(n) orphaned in-flight job(s) — prior drainer died mid-encode")
                            }
                        } catch {
                            corpusIngestLog.error(
                                "encode drain lease acquired: reclaimInFlight failed: \(error, privacy: .public)")
                        }
                    }
                } else {
                    // Another process holds a fresh lease — stand down as a warm
                    // standby and re-check well within the TTL so we take over
                    // promptly if it dies. (Idempotent ingest makes a rare brief
                    // two-drainer overlap during takeover harmless.)
                    state.heldLeaseAt = nil
                    return (state, .seconds(3))
                }
            } else if let held = state.heldLeaseAt, now.timeIntervalSince(held) >= DrainLease.heartbeatInterval {
                // Heartbeat: refresh while we hold without re-acquiring.
                lease.heartbeat(now: now)
                state.heldLeaseAt = now
            }
        }
        if await DrainClaimGate.refusesClaim(claimGate, at: .corpusEncode) {
            return DrainClaimGate.refusedPass(state, lease: drainLease)
        }
        do {
            let drained = try await drainIngestQueueOnce()
            if drained > 0 {
                state.pendingPublish = true
                return (state, .zero)  // drain the rest of the burst before publishing
            }
            if state.pendingPublish {
                try await publishVectorIndex()
                state.pendingPublish = false
            }
        } catch {
            corpusIngestLog.error("ingest drain loop error: \(error, privacy: .public)")
        }
        return (state, .milliseconds(15))
    }

    /// Ingest one drained job and return its terminal status without replying
    /// (the serial body shared by failure injection and batch fallback).
    ///
    /// AT-LEAST-ONCE: a transient ingest failure is retried in place up to
    /// `ingestMaxAttempts`. Content-addressed chunk IDs make retry idempotent.
    /// A permanent refusal is recorded on its first attempt without retrying.
    /// Undecodable jobs and exhausted retries return `.blocked`; successful
    /// ingests and empty text return `.done`. The drain replies after `onEncoded`.
    internal func ingestOne(job: Job) async -> ObservationStatus {
        guard let ij = try? IngestJob.from(job: job) else {
            corpusIngestLog.error("ingest job decode failed; replying blocked")
            return .blocked
        }
        guard !ij.text.isEmpty else { return .done }
        var lastError: (any Error)?
        for attempt in 1...Self.ingestMaxAttempts {
            do {
                // Test seam: a non-nil hook simulates a transient ingest failure
                // (nil in production — zero overhead).
                try _ingestFailureHook?(ij.sourceID)
                try await ingest(ij.text, sourceID: ij.sourceID, now: ij.capturedAt)
                refusedIngest[ij.sourceID] = nil
                return .done
            } catch {
                if let refusal = error as? CorpusKitError, refusal.isPermanentRefusal {
                    recordIngestRefusal(sourceID: ij.sourceID, refusal: refusal)
                    return .blocked
                }
                lastError = error
                corpusIngestLog.error(
                    "ingest attempt \(attempt, privacy: .public)/\(Self.ingestMaxAttempts, privacy: .public) failed for \(ij.sourceID, privacy: .public): \(error, privacy: .public)")
            }
        }
        corpusIngestLog.error(
            "ingest gave up after \(Self.ingestMaxAttempts, privacy: .public) attempts for \(ij.sourceID, privacy: .public); last error: \(String(describing: lastError), privacy: .public)")
        return .blocked
    }
}
