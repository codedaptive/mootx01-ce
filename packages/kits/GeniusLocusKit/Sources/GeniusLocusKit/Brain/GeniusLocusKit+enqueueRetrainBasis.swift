import Foundation

public extension GeniusLocusKit {
    /// Queue the basis retrain on this estate for `reason`, single occupancy per estate. The
    /// reason is kept for the next retrain drain even when no job is sent; `vocabularyDrift`
    /// wins over `censusDebt`. Returns whether a job was sent: `false` when the foreground gate
    /// is busy or a retrain is already queued. A stale handle throws `estateNotOpen`.
    @discardableResult
    func enqueueRetrainBasis(reason: RetrainBasisReason, in handle: EstateHandle, now: Date) async throws -> Bool {
        _ = try estate(for: handle)
        notePendingRetrainReason(reason, in: handle)
        if foregroundGate.isBusy || dutyQueued[handle]?.contains(.retrainBasis) == true { return false }
        return try await sendDutyJob(.retrainBasis, in: handle, now: now, since: derivedRebuildGenerations[handle])
    }
}
