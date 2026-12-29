import Foundation
import QueueKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// Queue one job for `kind` on this estate, single occupancy per estate and duty. Returns
    /// `false` when the foreground gate is busy (no count taken), one is already queued, the span-encode lane is off, or, for the
    /// debt-driven duties, the duty's calm holds on an unchanged estate (checked before any
    /// count) or the estate owes nothing (counted through `dutyDebt`); fact extraction also
    /// needs a runnable source. A stale handle throws `estateNotOpen`; `.retrainBasis` throws
    /// `retrainBasisReasonRequired` and queues nothing (`enqueueRetrainBasis` queues it).
    @discardableResult
    func enqueueDuty(_ kind: DutyKind, in handle: EstateHandle, now: Date) async throws -> Bool {
        guard kind != .retrainBasis else { throw GeniusLocusKitError.retrainBasisReasonRequired }
        _ = try estate(for: handle)
        if foregroundGate.isBusy { return false }
        let openGeneration = derivedRebuildGenerations[handle]
        if dutyQueued[handle]?.contains(kind) == true { return false }
        if kind == .spanEncode, await spanEncodeLaneOffReason(for: handle) != nil { return false }
        if kind != .factsBackfill {
            guard try await dutyCalmAllowsQueue(kind, in: handle, now: now),
                  try await dutyDebt(kind, in: handle, now: now) > 0 else { return false }
        }
        if kind == .factExtraction {
            guard try await factExtractionWorkStatus(handle, now: now).runnable > 0 else { return false }
        }
        return try await sendDutyJob(kind, in: handle, now: now, since: openGeneration)
    }
}
