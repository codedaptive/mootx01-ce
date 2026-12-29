// FederationStateActor+Events.swift
//
// FederationStateActor's event stream, current state and outbox time stamp.

import Foundation
import ConvergenceKit

extension FederationStateActor {
    /// ISO 8601 `enqueued_at` stamp for outbox entries.
    func iso8601Now() -> String {
        ISO8601DateFormatter().string(from: Date())
    }

    func attachSubscriber(_ continuation: AsyncStream<SyncEvent>.Continuation) {
        subscribers.append(continuation)
    }

    func emit(_ event: SyncEvent) {
        for s in subscribers { s.yield(event) }
    }

    var currentState: SyncState {
        if let m = manifest, isEnabled {
            return .enabled(zone: m.zoneIdentifier, lastPushAt: lastPushAt, lastPullAt: lastPullAt)
        }
        return .disabled
    }
}
