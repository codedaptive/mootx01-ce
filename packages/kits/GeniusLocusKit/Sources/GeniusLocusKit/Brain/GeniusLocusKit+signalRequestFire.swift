import Foundation
import SubstrateTypes
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit

public extension GeniusLocusKit {
    /// Fire an event-trigger signal explicitly. The `event` and
    /// `condition` trigger families do not have a wall-clock next-due;
    /// the application calls `signalRequestFire` to notify the
    /// scheduler that the event has occurred.
    func signalRequestFire(
        _ signalID: SignalID,
        in handle: EstateHandle,
        now: Date
    ) async throws {
        _ = try estate(for: handle)
        guard let scheduler = schedulers[handle] else {
            throw GeniusLocusKitError.schedulerNotStarted(estateUUID: handle.estateUUID)
        }
        try await scheduler.requestFire(signalID, now: now)
    }
}
