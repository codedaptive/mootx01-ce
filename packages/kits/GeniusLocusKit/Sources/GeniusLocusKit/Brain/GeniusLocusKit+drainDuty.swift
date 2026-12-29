import Foundation
import CorpusKitProviders
import LocusKit
import QueueKit
import SubstrateTypes

public extension GeniusLocusKit {

    /// Claim the jobs on `kind`'s stream, run ONE batch, reply done to every claimed job, and
    /// re-enqueue while debt remains, under the stream's claim lease (`leaseHeld` while another
    /// holder has it) with the checkpoints deferred. Returns before the lease, the checkpoints
    /// and the claim when `dutyEntryStandDown` stands down; pending jobs stay pending. A drain
    /// that claimed jobs settles the duty's calm (`settleDutyCalm`) unless it gave way to a
    /// foreground call and paid nothing. A claimed retrain takes the
    /// estate's pending reason, `censusDebt` when none is held: `censusDebt` with nothing owed
    /// replies done without running, `vocabularyDrift` always retrains. A failed batch replies with concerns and is
    /// rethrown. A stale handle throws `estateNotOpen`; so does an estate closed while its batch
    /// runs, and the claimed jobs then get no reply and stay in flight for the next mount to reclaim.
    func drainDuty(_ kind: DutyKind, in handle: EstateHandle, now: Date) async throws -> DutyDrainReport {
        _ = try estate(for: handle)
        if let standDown = try await dutyEntryStandDown(kind, in: handle, now: now) { return standDown }
        let claimLease = await acquireDutyClaimLease(kind, in: handle)
        if case .heldByOther = claimLease {
            var report = DutyDrainReport(kind: kind, jobsRun: 0, unitsPaid: 0,
                remainingDebt: try await dutyDebt(kind, in: handle, now: now))
            report.leaseHeld = true
            return report
        }
        defer { if case .held(let lease) = claimLease { lease.release() } }
        return try await withDeferredDutyCheckpoints(handle) { [self] in
            try await drainDutyBody(kind, in: handle, now: now)
        }
    }

    private func drainDutyBody(_ kind: DutyKind, in handle: EstateHandle, now: Date) async throws -> DutyDrainReport {
        let openGeneration = derivedRebuildGenerations[handle]
        var wrote = false
        defer { if wrote, isStillOpen(handle, since: openGeneration) { bumpRecallGeneration(handle) } }
        let (queue, _) = try await ensureDreamingQueue(for: handle)
        let extraction = kind == .factExtraction
            ? try await prepareFactExtractionBatch(handle, limit: dutyLimits(for: handle).factExtractionBatch, now: now) : nil
        if kind == .factExtraction && extraction == nil {
            var report = DutyDrainReport(kind: kind, jobsRun: 0, unitsPaid: 0,
                remainingDebt: try await dutyDebt(kind, in: handle, now: now))
            if report.remainingDebt > 0 { report.leaseHeld = await factExtractionLeaseHeldElsewhere(handle) }
            return report
        }
        let batch = try await DutyBatchStep.drain(kind).run {
            try await queue.drain(stream: kind.streamID, limit: QueueClaim.defaultBatchLimit)
        }
        guard isStillOpen(handle, since: openGeneration) else { throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID) }
        dutyQueued[handle]?.remove(kind)
        dutyCensusByHandle[handle]?.queuedAt[kind] = nil
        var retrainReason = RetrainBasisReason.censusDebt
        if kind == .retrainBasis, !batch.isEmpty {
            retrainReason = pendingRetrainReasons.removeValue(forKey: handle) ?? .censusDebt
            if retrainReason == .censusDebt, try await dutyDebt(kind, in: handle, now: now) == 0 {
                return DutyDrainReport(kind: kind, jobsRun: await replyDutyJobsDone(batch, queue: queue, kind: kind, in: handle),
                                       unitsPaid: 0, remainingDebt: 0)
            }
        }
        var jobsRun = 0
        var unitsPaid = 0
        var advanced = false
        var subjectReport: SubjectBackfillReport?
        var factsFiled = 0
        var gaveWay = false
        var retrainOutcome = DutyRetrainOutcome.noRetrainRan
        if !batch.isEmpty {
            do {
                if kind == .factExtraction {
                    let result = try await extraction!.run()
                    unitsPaid = result.completedSources
                    advanced = result.madeProgress
                    guard isStillOpen(handle, since: openGeneration) else { throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID) }
                    factsFiled = result.factsFiled
                    if factsFiled > 0 { dutyBatchRan(.spanEncode, in: handle) }
                } else {
                    (unitsPaid, subjectReport, gaveWay, advanced, retrainOutcome) = try await runDutyBatch(
                        kind, in: handle, now: now, retrainReason: retrainReason)
                    guard isStillOpen(handle, since: openGeneration) else { throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID) }
                    try await markDutyBatchCensus(kind, unitsPaid: unitsPaid, in: handle, since: openGeneration)
                }
            } catch {
                if case GeniusLocusKitError.estateNotOpen = error { throw error }
                wrote = true
                for entry in batch {
                    try? await queue.reply(to: entry.job.id, status: .doneWithConcerns, artifacts: [])
                }
                GLKLog.kit.error(
                    "duty \(kind.rawValue, privacy: .public) batch failed (estate \(handle.estateUUID, privacy: .public)): \(String(describing: error), privacy: .public)")
                throw error
            }
            jobsRun = await replyDutyJobsDone(batch, queue: queue, kind: kind, in: handle)
        }
        wrote = unitsPaid > 0 || factsFiled > 0 || (subjectReport?.refused ?? 0) > 0
            || (kind == .rootRebuild && !batch.isEmpty)
        if factsFiled > 0 { try await noteFactsPublished(in: handle) }
        let yielding = foregroundGate.dutySettleYields
        let remaining = yielding
            ? dutyCensusHeld(kind, in: handle)
            : try await dutyDebt(kind, in: handle, now: now)
        guard isStillOpen(handle, since: openGeneration) else { throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID) }
        let calmUnits = dutyPassCalmUnits(kind: kind, unitsPaid: unitsPaid, advanced: advanced)
        if dutyPassSettlesCalm(jobsRun: jobsRun, unitsPaid: calmUnits, yielding: yielding, gaveWay: gaveWay) {
            try await settleDutyCalm(kind, in: handle, unitsPaid: calmUnits, remaining: remaining, now: now)
        }
        if dutyPassRequeues(kind: kind, jobsRun: jobsRun, advanced: advanced, remaining: remaining,
                            yielding: yielding, gaveWay: gaveWay) {
            if gaveWay {
                try await requeueDutyAfterGiveWay(kind, in: handle, now: now, since: openGeneration)
            } else {
                _ = try await enqueueDuty(kind, in: handle, now: now)
            }
        }
        var report = DutyDrainReport(kind: kind, jobsRun: jobsRun, unitsPaid: unitsPaid, remainingDebt: remaining)
        report.madeProgress = advanced
        report.refused = subjectReport?.refused ?? 0
        report.skippedInadmissible = subjectReport?.skippedInadmissible ?? 0
        report.retrainOutcome = retrainOutcome
        return report
    }

    private func replyDutyJobsDone(_ batch: [(job: Job, sessionID: SessionID)], queue: QueueKit,
                                   kind: DutyKind, in handle: EstateHandle) async -> Int {
        for entry in batch {
            do {
                try await queue.reply(to: entry.job.id, status: .done, artifacts: [])
            } catch {
                GLKLog.kit.error(
                    "duty \(kind.rawValue, privacy: .public) reply failed for \(entry.job.id.rawValue, privacy: .public) (estate \(handle.estateUUID, privacy: .public)): \(String(describing: error), privacy: .public)")
            }
        }
        return batch.count
    }
}
