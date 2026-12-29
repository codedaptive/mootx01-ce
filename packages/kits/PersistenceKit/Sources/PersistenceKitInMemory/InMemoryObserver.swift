// InMemoryObserver.swift

import Foundation
import PersistenceKit

final class InMemoryObserver: StorageObserver, Sendable {
    let registry: ObserverRegistry

    init(registry: ObserverRegistry) {
        self.registry = registry
    }

    func observe(table: String, events: Set<StorageEvent>) -> AsyncStream<TableChange> {
        // `register` records the subscription synchronously and returns its
        // stream, so the subscription is live before `observe()` returns —
        // no bridge Task, no window for an immediately-following insert to
        // race ahead of registration.
        registry.register(table: table, events: events)
    }

    func observeBlobs() -> AsyncStream<BlobChange> {
        registry.registerBlobs()
    }

    func observeDirtyChain() -> AsyncStream<DirtyChainEvent> {
        registry.registerDirtyChain()
    }
}
