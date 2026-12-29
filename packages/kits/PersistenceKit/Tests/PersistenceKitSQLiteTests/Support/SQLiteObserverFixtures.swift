// SQLiteObserverFixtures.swift
// SQLiteObserverTests setup: the storage, both schemas and the read up to an injected marker.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport

extension SQLiteObserverTests {

    func makeStorage() throws -> SQLiteStorage {
        let dbURL = PersistenceScratchDirectory.url("test.sqlite")
        return try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dbURL, busyTimeout: 5.0)
        ))
    }

    func makeSchema() -> SchemaDeclaration {
        SchemaDeclaration(
            kitID: "ObserverTestKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "items",
                    columns: [.uuid("row_id"), .text("label"), .bitmap("flags")],
                    primaryKey: ["row_id"]
                )
            ]
        )
    }

    /// The injected marker follows any real update/delete notifications. An
    /// empty prefix is allowed: these cases check only that no nil key is emitted.
    func beforeMarker(
        _ stream: AsyncStream<TableChange>, storage: SQLiteStorage, event: StorageEvent
    ) async -> [TableChange] {
        let key = UUID()
        let registry = await storage.backend.observerRegistry
        registry?.notify(TableChange(table: "items", event: event, rowKey: key))
        var changes: [TableChange] = []
        for await change in stream {
            if change.rowKey == key { return changes }
            changes.append(change)
        }
        Issue.record("the observer marker did not arrive")
        return changes
    }

    /// Schema whose primary key column is named "id" rather than "row_id" —
    /// the exact shape that exposed the bug: `extractRowKey` only ever looked
    /// at a literal `"row_id"` key in the values dict, so on a table like this
    /// it always fell through to the `UUID()` random fallback.
    func makeSchemaWithNonRowIdPrimaryKey() -> SchemaDeclaration {
        SchemaDeclaration(
            kitID: "ObserverTestKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "docs",
                    columns: [.uuid("id"), .text("label")],
                    primaryKey: ["id"]
                )
            ]
        )
    }
}
