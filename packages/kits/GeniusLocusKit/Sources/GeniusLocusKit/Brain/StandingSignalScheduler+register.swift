import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import LocusKit

extension StandingSignalScheduler {
    /// Register a signal. Returns the SignalID the application uses
    /// for every subsequent call. The signal starts in `.idle`; the
    /// next `tick(now:)` call evaluates whether it is due.
    public func register(_ spec: SignalSpec, registeredAt now: Date) -> SignalID {
        let id = SignalID.generate()
        signals[id] = spec
        states[id] = .idle
        emissionCount[id] = 0
        recentDiagnostics[id] = []
        recentOutcomes[id] = []
        subscribers[id] = [:]
        // Interval triggers schedule first run at `now + interval`.
        // Event and condition triggers do not have a wall-clock next-due.
        if case .interval = spec.trigger {
            lastRunAt[id] = now
        }
        GLKLog.standingSignalScheduler.debug("Registered signal \(spec.name, privacy: .public) as \(id.rawValue, privacy: .public)")
        return id
    }

    /// Unregister a signal. Idempotent — unregistering an unknown
    /// SignalID is a no-op. Returns whether the signal was present.
    @discardableResult
    public func unregister(_ id: SignalID) -> Bool {
        let present = signals.removeValue(forKey: id) != nil
        states.removeValue(forKey: id)
        lastRunAt.removeValue(forKey: id)
        lastEmittedAt.removeValue(forKey: id)
        emissionCount.removeValue(forKey: id)
        recentDiagnostics.removeValue(forKey: id)
        recentOutcomes.removeValue(forKey: id)
        subscribers.removeValue(forKey: id)
        return present
    }
}
