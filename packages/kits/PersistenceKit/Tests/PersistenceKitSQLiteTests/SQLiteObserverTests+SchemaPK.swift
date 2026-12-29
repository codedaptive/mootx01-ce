// SQLiteObserverTests+SchemaPK.swift
// SQLiteObserverTests: insert and upsert keys and notifications follow the schema-declared primary key.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport

extension SQLiteObserverTests {

    // MARK: - extractRowKey honors the schema-declared PK, not a hardcoded "row_id"

    @Test func insertReturnsRealSchemaPKNotRandomUUID() async throws {
        let storage = try makeStorage()
        try await storage.open(schema: makeSchemaWithNonRowIdPrimaryKey())

        let realID = UUID()
        let handle = try await storage.rowStore.insert(
            table: "docs",
            values: ["id": .uuid(realID), "label": .text("a")]
        )

        // extractRowKey must find "id" in values, not only "row_id"; otherwise
        // handle.key is a freshly-minted random UUID that never matches `realID`,
        // an outbound identity fork.
        #expect(handle.key == realID, "insert must return the schema-declared PK value, not a random UUID")

        await storage.close()
    }

    @Test func insertNotificationCarriesRealSchemaPK() async throws {
        let storage = try makeStorage()
        try await storage.open(schema: makeSchemaWithNonRowIdPrimaryKey())

        let stream = storage.observer.observe(table: "docs", events: [.insert])
        let collected = Task<TableChange?, Never> {
            for await change in stream { return change }
            return nil
        }

        let realID = UUID()
        _ = try await storage.rowStore.insert(
            table: "docs",
            values: ["id": .uuid(realID), "label": .text("b")]
        )

        let change = await withTaskGroup(of: TableChange?.self) { group in
            group.addTask { await collected.value }
            group.addTask {
                try? await Task.sleep(for: .seconds(10))
                collected.cancel()
                return nil
            }
            let result = await group.next() ?? nil
            group.cancelAll()
            return result
        }

        #expect(change != nil, "insert must fire a notification")
        #expect(change?.rowKey == realID, "insert notification must carry the schema-declared PK, not a random UUID")

        await storage.close()
    }

    @Test func upsertReturnsRealSchemaPKNotRandomUUID() async throws {
        let storage = try makeStorage()
        try await storage.open(schema: makeSchemaWithNonRowIdPrimaryKey())

        let realID = UUID()
        let handle = try await storage.rowStore.upsert(
            table: "docs",
            values: ["id": .uuid(realID), "label": .text("c")],
            conflictColumns: ["id"]
        )

        #expect(handle.key == realID, "upsert must return the schema-declared PK value, not a random UUID")

        await storage.close()
    }
}
