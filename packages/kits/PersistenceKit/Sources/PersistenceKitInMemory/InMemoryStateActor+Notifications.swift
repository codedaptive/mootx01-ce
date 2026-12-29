// InMemoryStateActor+Notifications.swift
//
// Row change notification from the state actor, buffered while a transaction is open.

import Foundation
import PersistenceKit
import SubstrateTypes

extension InMemoryStateActor {
    func notify(_ change: TableChange) async {
        if isBufferingNotifications {
            pendingRowNotifications.append(change)
            return
        }
        if let registry = observerRegistry {
            // Awaited, not fire-and-forget: changes are delivered to observers in
            // the exact order their mutations were applied. A
            // `Task { await registry.notify(change) }` would spawn one unordered task
            // per change, so concurrent/sequential mutations could be observed
            // out of order (see InMemoryObserverTests.insertNotification).
            await registry.notify(change)
        }
    }
}
