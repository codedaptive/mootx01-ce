import Foundation
import MootProductIdentity
import OSLog
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import LocusKit

extension StandingSignalScheduler {
    /// Snapshot of the registered signals' current status. Architecture
    /// spec §7.8.5: `signalStatus() -> [SignalReport]`.
    public func report() -> [SignalReport] {
        signals.keys.sorted { $0.rawValue < $1.rawValue }.compactMap { id in
            guard let spec = signals[id] else { return nil }
            return SignalReport(
                signalID: id,
                name: spec.name,
                triggerTag: triggerTag(spec.trigger),
                state: states[id] ?? .idle,
                lastRunAt: lastRunAt[id],
                lastEmittedAt: lastEmittedAt[id],
                emissionCount: emissionCount[id] ?? 0,
                recentDiagnostics: recentDiagnostics[id] ?? [],
                recentOutcomes: recentOutcomes[id] ?? [],
                concurrencyPolicy: spec.concurrencyPolicy)
        }
    }
}
