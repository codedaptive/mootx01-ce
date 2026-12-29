import Foundation

public extension GeniusLocusKit {
    func writeQueuedRecallTraces(_ handle: EstateHandle, now: Date) async throws -> RecallTraceWriteReport {
        _ = try estate(for: handle)
        let openGeneration = derivedRebuildGenerations[handle]
        if let next = recallTraceCalm[handle]?.nextAttemptAt, now < next {
            return RecallTraceWriteReport(deferred: true)
        }
        let report = await writeRecallTraceJobs(handle, gate: foregroundGate)
        guard !report.gaveWay else { return report }
        let pending = await pendingRecallTraceJobs(handle)
        guard isStillOpen(handle, since: openGeneration) else { return report }
        guard report.jobsWritten == 0, pending > 0 else {
            recallTraceCalm[handle] = nil
            return report
        }
        let passes = (recallTraceCalm[handle]?.noProgressPasses ?? 0) + 1
        recallTraceCalm[handle] = DutyCalm(
            settledCursor: nil, settledCounter: 0, noProgressPasses: passes,
            nextAttemptAt: now.addingTimeInterval(CalmSchedule.backoffWait(passes: passes)))
        return report
    }
}
