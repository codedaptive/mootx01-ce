// PostgreSQLChangeBuffer.swift
//
// The outer transaction's buffered notifications.

import Foundation
import PersistenceKit

/// The outer transaction's notifications: drained after COMMIT, discarded on error.
struct PostgreSQLChangeBuffer: Sendable {
    private var changes: [PostgreSQLPendingChange] = []

    init() {}

    mutating func record(_ change: PostgreSQLPendingChange) {
        changes.append(change)
    }

    mutating func drain() -> [PostgreSQLPendingChange] {
        let committed = changes
        changes.removeAll()
        return committed
    }

    mutating func discard() {
        changes.removeAll()
    }
}
