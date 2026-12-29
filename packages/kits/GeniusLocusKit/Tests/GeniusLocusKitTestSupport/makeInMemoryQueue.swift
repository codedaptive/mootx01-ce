import PersistenceKitInMemory
import QueueKit

/// A fresh queue over its own in-memory store, for a test that runs the estate upgrade.
public func makeInMemoryQueue() async throws -> QueueKit {
    let storage = makeInMemoryStorage()
    try await PersistenceKitBackend.openSchema(on: storage)
    return QueueKit(backend: PersistenceKitBackend(storage: storage))
}
