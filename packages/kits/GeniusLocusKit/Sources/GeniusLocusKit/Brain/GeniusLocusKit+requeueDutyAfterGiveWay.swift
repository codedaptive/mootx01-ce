import Foundation

extension GeniusLocusKit {
    func requeueDutyAfterGiveWay(_ kind: DutyKind, in handle: EstateHandle, now: Date,
                                 since openGeneration: UInt64?) async throws {
        if dutyQueued[handle]?.contains(kind) == true { return }
        _ = try await sendDutyJob(kind, in: handle, now: now, since: openGeneration)
    }
}
