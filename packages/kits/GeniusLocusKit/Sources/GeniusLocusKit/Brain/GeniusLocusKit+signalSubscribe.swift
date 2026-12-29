import Foundation
import SubstrateTypes
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit

public extension GeniusLocusKit {
    /// Receive a callback whenever the named signal emits.
    /// Architecture spec §7.8.5:
    /// `signalSubscribe(SignalID, callback)`.
    @discardableResult
    func signalSubscribe(
        _ signalID: SignalID,
        in handle: EstateHandle,
        callback: @escaping @Sendable (SignalEmission) -> Void
    ) async throws -> SubscriptionID {
        _ = try estate(for: handle)
        guard let scheduler = schedulers[handle] else {
            throw GeniusLocusKitError.schedulerNotStarted(estateUUID: handle.estateUUID)
        }
        return try await scheduler.subscribe(signalID, callback: callback)
    }

    /// Detach a previously-installed subscription. Architecture spec
    /// §7.8.5: `signalUnsubscribe(SignalID)`. Idempotent — calling
    /// against a stale SubscriptionID or an unknown SignalID is a
    /// no-op.
    func signalUnsubscribe(
        _ signalID: SignalID,
        subscription: SubscriptionID,
        in handle: EstateHandle
    ) async throws {
        _ = try estate(for: handle)
        guard let scheduler = schedulers[handle] else {
            // No scheduler means no subscriptions ever existed; the
            // idempotent contract surfaces this as success rather
            // than an error.
            return
        }
        await scheduler.unsubscribe(signalID, subscription)
    }
}
