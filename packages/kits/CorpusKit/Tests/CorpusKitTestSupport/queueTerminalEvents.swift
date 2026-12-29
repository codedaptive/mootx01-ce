// The row-update events of a Corpus ingest queue, observed by the unit and integration
// drain suites to see jobs finish.
import Foundation
import PersistenceKit
import QueueKit

/// Subscribe on the worker's actual queue connection before it can reply.
public func queueTerminalEvents(_ queue: QueueKit) throws -> AsyncStream<TableChange> {
    guard let backend = queue.backend as? PersistenceKitBackend else {
        throw DrainEventWaitError.backendNotPersistenceKit
    }
    return backend.storage.observer.observe(table: queueKitTableName, events: [.update])
}
