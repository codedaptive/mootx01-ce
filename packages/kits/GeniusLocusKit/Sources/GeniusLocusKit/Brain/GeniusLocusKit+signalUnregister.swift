import Foundation
import SubstrateTypes
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit

public extension GeniusLocusKit {
    /// Remove a standing signal and its subscriptions. Unknown signals or an
    /// estate without a scheduler return false; stale estate handles throw.
    @discardableResult
    func signalUnregister(_ signalID: SignalID, in handle: EstateHandle) async throws -> Bool {
        _ = try estate(for: handle)
        guard let scheduler = schedulers[handle] else { return false }
        return await scheduler.unregister(signalID)
    }
}
