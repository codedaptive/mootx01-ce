// CommitNotificationStreamFixtures.swift
// CommitNotificationTests setup: observer markers and stream readers.

import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import PersistenceKitInMemory
import PersistenceKitTestSupport

extension CommitNotificationTests {

    /// Injects a FIFO boundary without writing or committing another row.
    func rowMarker(_ storage: any Storage, table: String = "items") async -> UUID {
        let key = UUID()
        let change = TableChange(table: table, event: .insert, rowKey: key)
        if let storage = storage as? SQLiteStorage {
            let registry = await storage.backend.observerRegistry
            registry?.notify(change)
        } else if let storage = storage as? InMemoryStorage {
            await storage.observerRegistry.notify(change)
        }
        return key
    }

    /// Blob streams use the same ordered registry delivery as row streams.
    func blobMarker(_ storage: any Storage) async -> String {
        let key = "marker-\(UUID().uuidString)"
        let change = BlobChange(key: key, event: .put)
        if let storage = storage as? SQLiteStorage {
            let registry = await storage.backend.observerRegistry
            registry?.notifyBlob(change)
        } else if let storage = storage as? InMemoryStorage {
            await storage.observerRegistry.notifyBlob(change)
        }
        return key
    }

    func rowChanges(
        _ stream: AsyncStream<TableChange>, storage: any Storage, table: String = "items"
    ) async -> [TableChange] {
        let marker = await rowMarker(storage, table: table)
        return await readChanges(stream, until: { $0.rowKey == marker })
    }

    /// Reads every element before an injected marker. The timeout is only a
    /// hang guard for a missing marker, never a settle or absence window.
    func readChanges<Element: Sendable>(
        _ stream: AsyncStream<Element>, until isMarker: @escaping @Sendable (Element) -> Bool
    ) async -> [Element] {
        await withTaskGroup(of: [Element]?.self) { group in
            group.addTask {
                var changes: [Element] = []
                for await change in stream {
                    if isMarker(change) { return changes }
                    changes.append(change)
                }
                return nil
            }
            group.addTask {
                try? await Task.sleep(for: .seconds(10))
                return nil
            }
            let changes = await group.next() ?? nil
            group.cancelAll()
            if let changes { return changes }
            Issue.record("The observer marker did not arrive")
            return []
        }
    }

    /// The first event is read after a marker has been injected behind the write.
    /// A missed write therefore returns the marker and fails the key assertion.
    enum Arrival<Element: Sendable>: Sendable {
        case element(Element)
        case finished
    }

    func firstArrival<Element: Sendable>(
        _ stream: AsyncStream<Element>
    ) async -> Arrival<Element> {
        var iterator = stream.makeAsyncIterator()
        if let element = await iterator.next() { return .element(element) }
        return .finished
    }
}
