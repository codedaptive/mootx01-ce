// SQLiteUnobservedUpdateFixtures.swift
// SQLiteUnobservedUpdateTests setup: the three stored rows, the subscriptions and the marker-bounded change capture.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitTestSupport
@testable import PersistenceKitSQLite

/// The stream a transaction block registered, carried out of the @Sendable block.
actor RegisteredStream {
    var stream: AsyncStream<TableChange>?
    func set(_ stream: AsyncStream<TableChange>) { self.stream = stream }
}

extension SQLiteUnobservedUpdateTests {
    static let rowA = UUID(uuidString: "11111111-1111-4111-8111-111111111111")!
    static let rowB = UUID(uuidString: "22222222-2222-4222-8222-222222222222")!
    static let rowC = UUID(uuidString: "33333333-3333-4333-8333-333333333333")!

    var tagA: StoragePredicate { .eq(Column(table: "things", name: "tag"), .text("a")) }

    func makeStorage() async throws -> SQLiteStorage {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: PersistenceScratchDirectory.url("unobserved-update.sqlite"), busyTimeout: 5.0)))
        let columns: [ColumnDeclaration] = [.uuid("id"), .uuid("owner_id"), .text("name"), .text("tag")]
        try await storage.open(schema: SchemaDeclaration(kitID: "SQLiteUnobservedUpdate", version: 1, tables: [
            TableDeclaration(name: "things", columns: columns, primaryKey: ["id"]),
            TableDeclaration(name: "others", columns: [.uuid("id")], primaryKey: ["id"]),
        ]))
        // Raw SQL stores an owner_id the typed reader refuses; the key stays decodable.
        try await storage.backend.connection.exec("""
            INSERT INTO "things" ("id", "owner_id", "name", "tag")
            VALUES ('\(Self.rowA.uuidString)', 'not-a-uuid', 'before', 'a')
            """)
        for (key, tag) in [(Self.rowB, "a"), (Self.rowC, "b")] {
            _ = try await storage.rowStore.insert(table: "things", values: [
                "id": .uuid(key), "owner_id": .uuid(UUID()), "name": .text("before"), "tag": .text(tag)])
        }
        return storage
    }

    func subscribe(_ watcher: Watcher, _ storage: SQLiteStorage) async throws -> AsyncStream<TableChange>? {
        switch watcher {
        case .none: return nil
        case .otherTableUpdate: return storage.observer.observe(table: "others", events: [.insert, .update])
        case .sameTableInsertDelete: return storage.observer.observe(table: "things", events: [.insert, .delete])
        case .sameTableUpdate: return storage.observer.observe(table: "things", events: [.insert, .update])
        case .allTables:
            let registry = try #require(await storage.backend.observerRegistry)
            return registry.registerAllTables()
        }
    }

    /// Inserts a marker row into `table` and returns what `stream` got before it.
    func changesBeforeMarker(
        _ stream: AsyncStream<TableChange>, _ storage: SQLiteStorage, table: String
    ) async throws -> [TableChange] {
        let marker = UUID()
        let values: [String: TypedValue] = table == "others" ? ["id": .uuid(marker)]
            : ["id": .uuid(marker), "owner_id": .uuid(UUID()), "name": .text("marker"), "tag": .text("marker")]
        _ = try await storage.rowStore.insert(table: table, values: values)
        var seen: [TableChange] = []
        for await change in stream {
            if change.event == .insert, change.rowKey == marker { return seen }
            seen.append(change)
        }
        Issue.record("the marker insert on \(table) never reached the subscriber")
        return seen
    }

    /// Each row's name by key, read as raw text: the typed reader refuses row A.
    func storedNames(_ storage: SQLiteStorage) async throws -> [UUID: String] {
        let stmt = try await storage.backend.connection.prepare("SELECT \"id\", \"name\" FROM \"things\"")
        defer { stmt.finalize() }
        var names: [UUID: String] = [:]
        while try stmt.step() {
            if let id = stmt.columnText(0).flatMap(UUID.init(uuidString:)) { names[id] = stmt.columnText(1) }
        }
        return names
    }
}
