// PostgreSQLObserver.swift
//
// PostgreSQL-local, subscribe-first row and blob observation. Store writes record
// on their transaction context, or deliver inline after an autocommit statement.

import Foundation
import PersistenceKit

final class PostgreSQLObserver: StorageObserver, Sendable {
    let registry: PostgreSQLObserverRegistry

    init(registry: PostgreSQLObserverRegistry) {
        self.registry = registry
    }

    func observe(table: String, events: Set<StorageEvent>) -> AsyncStream<TableChange> {
        registry.register(table: table, events: events)
    }

    func observeBlobs() -> AsyncStream<BlobChange> {
        registry.registerBlobs()
    }
}
