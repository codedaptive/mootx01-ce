import Foundation
import SubstrateTypes
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit

public extension GeniusLocusKit {
    /// Advance the addressed estate's scheduler at `now`. Each scheduler is
    /// independent; per the single-serial-lane decision they do not
    /// share a lane across estates. The caller iterates one tick per
    /// estate.
    func signalTick(in handle: EstateHandle, now: Date) async throws {
        _ = try estate(for: handle)
        guard let scheduler = schedulers[handle] else {
            throw GeniusLocusKitError.schedulerNotStarted(estateUUID: handle.estateUUID)
        }
        // Row-debt duties ride QueueKit (DutyKind.swift): the tick only
        // QUEUES what the estate owes. The host's duty worker pays the
        // batches off the tick (§ DUTY_LIFECYCLE), so a model-bound batch
        // never stalls the brain.
        try await enqueueOwedDuties(in: handle, now: now)
        try await scheduler.tick(now: now)
    }
}
