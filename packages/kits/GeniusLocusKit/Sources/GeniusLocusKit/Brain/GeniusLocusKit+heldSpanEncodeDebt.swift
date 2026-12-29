import Foundation

extension GeniusLocusKit {
    /// The span-encode debt while its lane is off: the count held for this open, taken once
    /// when none is held, never folded or recounted.
    func heldSpanEncodeDebt(in handle: EstateHandle, now: Date, since openGeneration: UInt64?) async throws -> Int {
        guard let held = dutyCensusByHandle[handle]?.counts[.spanEncode] else {
            return try await takeDutyCount(.spanEncode, in: handle, now: now, since: openGeneration)
        }
        guard isStillOpen(handle, since: openGeneration) else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        recordDutyReading(.spanEncode, count: held, in: handle, now: now)
        return held
    }
}
