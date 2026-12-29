import Foundation
import MootProductIdentity
import OSLog
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import LocusKit

extension StandingSignalScheduler {
    internal func drainAll(now: Date) async throws {
        // The signals stream lease is taken for the drain and heartbeated per
        // batch (§ DUTY_LIFECYCLE): the GC sweep reclaims in-flight signal
        // jobs only when no fresh lease is held, so a running job is never
        // handed back mid-flight. Held by another drainer → stand down. The
        // wall clock is used because the lease is infrastructure, not the
        // deterministic engine `now`.
        if let lease = drainLease, !lease.tryAcquire(now: Date()) { return }
        defer { drainLease?.release() }
        // The serial-lane decision: a single drainer claims jobs at
        // `.serializable` isolation. We drain until empty so a tick
        // returns once all enqueued work has been applied — there is
        // no background drainer task; the kit's actor model
        // already serialises across callers.
        //
        // Drain only the "signals" stream so we never claim encode or future
        // dreaming jobs that share the same queue.sqlite.
        while true {
            drainLease?.heartbeat(now: Date())
            let batch = try await queue.drain(stream: streamID, limit: QueueClaim.defaultBatchLimit)
            if batch.isEmpty { break }
            for entry in batch {
                let (jobID, signalID, emission) = try Self.decodeJob(entry.job)
                states[signalID] = .running
                let outcome = await applyEmission(emission, for: signalID, now: now)
                record(outcome: outcome, for: signalID)
                drainOrderLog.append((signalID: signalID, classTag: emission.classTag))
                trimRetention(&drainOrderLog)
                emissionCount[signalID] = (emissionCount[signalID] ?? 0) + 1
                // `lastEmittedAt` records the tick's `now`,
                // not the job's HLC — the HLC is for QueueKit ordering;
                // the report surface speaks Date.
                lastEmittedAt[signalID] = now
                // Subscribers fire after recording so signalStatus
                // observed from inside a callback reflects the update.
                for cb in (subscribers[signalID] ?? [:]).values {
                    cb(emission)
                }
                states[signalID] = .lastRan
                // Mark the queue row complete so QueueKit accounting
                // matches drain history. We surface scheduler-level
                // outcomes through `recentOutcomes`; QueueKit's
                // signal_status is set to `.done` to close the row.
                try await queue.reply(
                    to: jobID,
                    status: .done,
                    artifacts: [])
            }
        }
    }

    /// `now` is the drain's instant; every routed emission (both propose
    /// paths and associate) is stamped with it.
    private func applyEmission(
        _ emission: SignalEmission,
        for signalID: SignalID,
        now: Date
    ) async -> SignalRouteOutcome {
        switch emission {
        case .propose(let frame):
            return await dispatchPropose(frame: frame, now: now)
        case .associate(let frame):
            return await dispatchAssociate(frame: frame, now: now)
        case .mutateCandidate(let rowID, let kind):
            // §11.1: routed through `propose` for confirmation. We
            // translate to a ProposalFrame with the typed .mutateCandidate
            // kind so downstream consumers can pattern-match exhaustively.
            let frame = ProposalFrame(
                target: rowID,
                kind: .mutateCandidate,
                justification: "kind=\(String(describing: kind))")
            return await dispatchPropose(frame: frame, now: now)
        case .diagnostic(let report):
            recordDiagnostic(report, for: signalID)
            return .diagnosticRecorded
        }
    }

    private func record(outcome: SignalRouteOutcome, for signalID: SignalID) {
        var bucket = recentOutcomes[signalID] ?? []
        bucket.append(outcome)
        trimRetention(&bucket)
        recentOutcomes[signalID] = bucket
    }

    private func recordDiagnostic(_ report: DiagnosticReport, for signalID: SignalID) {
        var bucket = recentDiagnostics[signalID] ?? []
        bucket.append(report)
        trimRetention(&bucket)
        recentDiagnostics[signalID] = bucket
    }

    private func trimRetention<T>(_ array: inout [T]) {
        if array.count > Self.retention {
            array.removeFirst(array.count - Self.retention)
        }
    }

    private static func decodeJob(_ job: Job) throws -> (JobID, SignalID, SignalEmission) {
        let envelope = try SignalJobEnvelope.decode(from: job.payload)
        return (job.id, envelope.signalID, envelope.emission)
    }
}
