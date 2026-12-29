import Foundation
import MootProductIdentity
import OSLog
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import LocusKit

extension StandingSignalScheduler {
    /// Register a callback for emissions of `signalID`. Returns a
    /// SubscriptionID the caller passes to `unsubscribe` to detach.
    /// Throws `GeniusLocusKitError.signalNotRegistered` if the signal
    /// is not known.
    public func subscribe(
        _ signalID: SignalID,
        callback: @escaping @Sendable (SignalEmission) -> Void
    ) throws -> SubscriptionID {
        guard signals[signalID] != nil else {
            throw GeniusLocusKitError.schedulerSignalNotRegistered(signalID)
        }
        let sub = SubscriptionID.generate()
        var bucket = subscribers[signalID] ?? [:]
        bucket[sub] = callback
        subscribers[signalID] = bucket
        return sub
    }

    /// Detach a callback. Idempotent — detaching an unknown
    /// SubscriptionID, or detaching from an unregistered signal, is
    /// a no-op.
    public func unsubscribe(_ signalID: SignalID, _ subscription: SubscriptionID) {
        guard var bucket = subscribers[signalID] else { return }
        bucket.removeValue(forKey: subscription)
        subscribers[signalID] = bucket
    }
}
