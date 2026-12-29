import Foundation

extension GeniusLocusKit {
    func settleDutyCalm(_ kind: DutyKind, in handle: EstateHandle, unitsPaid: Int, remaining: Int,
                        now: Date) async throws {
        guard registry[handle] != nil else { return }
        guard unitsPaid == 0 else {
            dutyCensusByHandle[handle]?.calm[kind] = nil
            return
        }
        let openGeneration = derivedRebuildGenerations[handle]
        try await foldDutyCensus(in: handle, now: now)
        let counter = try await dutyFactChangeCounter(in: handle)
        guard isStillOpen(handle, since: openGeneration) else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        var census = dutyCensusByHandle[handle] ?? DutyCensus()
        let passes = remaining > 0 ? (census.calm[kind]?.noProgressPasses ?? 0) + 1 : 0
        census.calm[kind] = DutyCalm(
            settledCursor: census.cursor, settledCounter: counter, noProgressPasses: passes,
            nextAttemptAt: remaining > 0 ? now.addingTimeInterval(CalmSchedule.backoffWait(passes: passes)) : nil)
        dutyCensusByHandle[handle] = census
    }
}
