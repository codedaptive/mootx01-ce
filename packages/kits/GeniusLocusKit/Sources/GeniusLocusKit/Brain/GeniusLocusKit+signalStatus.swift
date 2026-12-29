import Foundation
import SubstrateTypes
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit

public extension GeniusLocusKit {
    /// Snapshot of every registered signal's status for the estate
    /// addressed by `handle`. Architecture spec §7.8.5:
    /// `signalStatus() -> [SignalReport]`. Raises
    /// `schedulerNotStarted` if no scheduler exists yet.
    func signalStatus(in handle: EstateHandle) async throws -> [SignalReport] {
        _ = try estate(for: handle)
        guard let scheduler = schedulers[handle] else {
            throw GeniusLocusKitError.schedulerNotStarted(estateUUID: handle.estateUUID)
        }
        return await scheduler.report()
    }
}
