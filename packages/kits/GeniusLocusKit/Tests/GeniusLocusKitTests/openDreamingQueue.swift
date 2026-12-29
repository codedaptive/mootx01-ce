// openDreamingQueue.swift
// Opens a SQLite estate's queue sibling so the DreamingQueueTests suite can read
// the dreaming stream directly.

import PersistenceKit
import PersistenceKitSQLite
import QueueKit

/// Open the per-estate queue sibling (`<stem>.queue.sqlite`) for direct inspection.
func openDreamingQueue(storage: SQLiteStorage) async throws -> QueueKit {
    let siblingCfg = try storage.configuration.queueSibling(filename: "queue.sqlite")
    let siblingStorage = try SQLiteStorage(configuration: siblingCfg)
    try await PersistenceKitBackend.openSchema(on: siblingStorage)
    return QueueKit(backend: PersistenceKitBackend(storage: siblingStorage))
}
