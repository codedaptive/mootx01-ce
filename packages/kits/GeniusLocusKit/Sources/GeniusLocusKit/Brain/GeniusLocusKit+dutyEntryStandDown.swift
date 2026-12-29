import Foundation

extension GeniusLocusKit {
    func dutyEntryStandDown(_ kind: DutyKind, in handle: EstateHandle, now: Date) async throws -> DutyDrainReport? {
        let held = { [self] in DutyDrainReport(kind: kind, jobsRun: 0, unitsPaid: 0,
                                               remainingDebt: dutyCensusHeld(kind, in: handle)) }
        if foregroundGate.isBusy { return held() }
        let census = dutyCensusByHandle[handle]
        if !CalmSchedule.idleStartAllows(lastLeftAt: foregroundGate.lastLeftAt,
                                         queuedAt: census?.queuedAt[kind], now: now) {
            return held()
        }
        if census?.calm[kind]?.nextAttemptAt != nil,
           let next = try await currentDutyCalm(kind, in: handle)?.nextAttemptAt, now < next {
            return held()
        }
        if kind == .spanEncode, await spanEncodeLaneOffReason(for: handle) != nil {
            return DutyDrainReport(kind: kind, jobsRun: 0, unitsPaid: 0,
                                   remainingDebt: try await dutyDebt(kind, in: handle, now: now))
        }
        if kind == .factExtraction, try await factExtractionWorkStatus(handle, now: now).runnable == 0 {
            return held()
        }
        return nil
    }
}
