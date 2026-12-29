import Foundation

public extension GeniusLocusKit {
    /// Queue every resident duty the census says may be owed (`dutyOwedByCensus`) and whose
    /// calm allows it (`dutyCalmAllowsQueue`), the signal tick's path.
    func enqueueOwedDuties(in handle: EstateHandle, now: Date) async throws {
        _ = try estate(for: handle)
        let openGeneration = derivedRebuildGenerations[handle]
        try await foldDutyCensus(in: handle, now: now)
        for kind in DutyKind.residentDuties {
            guard dutyQueued[handle]?.contains(kind) != true,
                  try await dutyOwedByCensus(kind, in: handle),
                  try await dutyCalmAllowsQueue(kind, in: handle, now: now) else { continue }
            guard kind == .retrainBasis else {
                _ = try await sendDutyJob(kind, in: handle, now: now, since: openGeneration)
                continue
            }
            guard isStillOpen(handle, since: openGeneration) else {
                throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
            }
            try await enqueueRetrainBasis(reason: .censusDebt, in: handle, now: now)
        }
    }
}
