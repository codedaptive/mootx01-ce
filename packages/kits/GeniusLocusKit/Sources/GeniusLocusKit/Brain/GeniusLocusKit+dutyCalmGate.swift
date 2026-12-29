import Foundation
import LocusKit

extension GeniusLocusKit {
    func dutyFactChangeCounter(in handle: EstateHandle) async throws -> Int64 {
        let stored = try await estate(for: handle).meta(key: CalmSchedule.factChangeCounterKey)
        return stored.flatMap { Int64($0) } ?? 0
    }

    /// `kind`'s settled calm while the estate is unchanged since it; nil when none is
    /// settled, or after a write (a moved fact counter or an audit event past the settled
    /// cursor), which drops the calm and returns the duty to its base cadence. One meta read
    /// and one audit read of a single event; no count, fold or scan.
    func currentDutyCalm(_ kind: DutyKind, in handle: EstateHandle) async throws -> DutyCalm? {
        let openGeneration = derivedRebuildGenerations[handle]
        guard let calm = dutyCensusByHandle[handle]?.calm[kind] else { return nil }
        let estate = try estate(for: handle)
        let unchanged = try await dutyFactChangeCounter(in: handle) == calm.settledCounter
        if unchanged, let cursor = calm.settledCursor,
           try await estate.auditEvents(after: cursor, limit: 1).isEmpty {
            return calm
        }
        guard isStillOpen(handle, since: openGeneration) else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        dutyCensusByHandle[handle]?.calm[kind] = nil
        return nil
    }

    /// Whether a queue-building path may queue `kind` at `now`: with no calm in force, or
    /// once its back-off time has come.
    func dutyCalmAllowsQueue(_ kind: DutyKind, in handle: EstateHandle, now: Date) async throws -> Bool {
        guard let calm = try await currentDutyCalm(kind, in: handle) else { return true }
        guard let next = calm.nextAttemptAt else { return false }
        return now >= next
    }
}
