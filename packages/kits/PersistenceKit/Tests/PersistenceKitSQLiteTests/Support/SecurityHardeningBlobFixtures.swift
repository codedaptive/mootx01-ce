// SecurityHardeningBlobFixtures.swift
// SecurityHardeningTests setup: the bounded first delivery and the blob-change marker read.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
// @testable: awaitBlobChanges reads the internal `SQLiteStorage.backend` for its observer registry.
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport

/// A known event must arrive; the bound only guards a broken delivery path.
func firstDelivered<Element: Sendable>(_ stream: AsyncStream<Element>) async -> Element? {
    await withTaskGroup(of: Element?.self) { group in
        group.addTask {
            for await element in stream { return element }
            return nil
        }
        group.addTask {
            try? await Task.sleep(for: .seconds(10))
            return nil
        }
        let first = await group.next() ?? nil
        group.cancelAll()
        return first
    }
}

/// Reads through a registry marker without committing while an outer transaction
/// is open. FIFO delivery makes its prefix the complete real notification list.
func awaitBlobChanges(
    _ stream: AsyncStream<BlobChange>, storage: SQLiteStorage
) async -> [BlobChange] {
    let marker = "marker-\(UUID().uuidString)"
    let change = BlobChange(key: marker, event: .put)
    let registry = await storage.backend.observerRegistry
    registry?.notifyBlob(change)
    var changes: [BlobChange] = []
    for await change in stream {
        if change.key == marker { return changes }
        changes.append(change)
    }
    Issue.record("the blob observer marker did not arrive")
    return changes
}
