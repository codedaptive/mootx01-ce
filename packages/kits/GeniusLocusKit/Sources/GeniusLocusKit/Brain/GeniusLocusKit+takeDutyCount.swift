import Foundation

extension GeniusLocusKit {
    /// Count `kind` fresh and keep the count as the census's clean answer and reading.
    /// A count that gave way to foreground work answers the held count and keeps nothing.
    func takeDutyCount(_ kind: DutyKind, in handle: EstateHandle, now: Date,
                       since openGeneration: UInt64?) async throws -> Int {
        guard let count = try await countDutyDebt(kind, in: handle, now: now) else {
            return dutyCensusHeld(kind, in: handle)
        }
        guard isStillOpen(handle, since: openGeneration) else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        var census = dutyCensusByHandle[handle] ?? DutyCensus()
        census.counts[kind] = count
        census.dirty.remove(kind)
        dutyCensusByHandle[handle] = census
        recordDutyReading(kind, count: count, in: handle, now: now)
        return count
    }
}
