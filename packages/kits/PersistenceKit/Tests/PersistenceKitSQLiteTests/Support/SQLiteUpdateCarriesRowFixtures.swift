// SQLiteUpdateCarriesRowFixtures.swift
// SQLiteUpdateCarriesRowTests setup: the schema, the marker-bounded change capture and the row checks.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

/// The error a rolled-back transaction block throws.
struct UpdateCarriesRowRolledBack: Error {}

extension SQLiteUpdateCarriesRowTests {

    static let schema = SchemaDeclaration(
        kitID: "SQLiteUpdateCarriesRow",
        version: 1,
        tables: [
            TableDeclaration(
                name: "items",
                columns: [.uuid("row_id"), .text("body"), .int("n"), .text("tag")],
                primaryKey: ["row_id"]),
            TableDeclaration(
                name: "facts",
                columns: [.text("id"), .text("body")],
                primaryKey: ["id"]),
            TableDeclaration(
                name: "flagged",
                columns: [.uuid("row_id"), .bitmap("flags"), .text("body"), .text("tag")],
                primaryKey: ["row_id"],
                generatedColumns: [
                    GeneratedColumn(name: "low", type: .int, expression: .bitAnd(.column("flags"), .literal(0xF))),
                ]),
            TableDeclaration(
                name: "keyless",
                columns: [.uuid("row_id"), .text("body"), .text("tag")],
                primaryKey: []),
            TableDeclaration(
                name: "refs",
                columns: [.uuid("row_id"), .uuid("ref"), .text("tag")],
                primaryKey: ["row_id"]),
        ])

    func makeStorage(_ schema: SchemaDeclaration = Self.schema) async throws -> SQLiteStorage {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: PersistenceScratchDirectory.url("update-carries-row.sqlite"), busyTimeout: 5.0)
        ))
        try await storage.open(schema: schema)
        return storage
    }

    /// A row of `table` no case writes otherwise; its insert ends a case's changes.
    func markerValues(_ table: String) -> [String: TypedValue] {
        switch table {
        case "items":
            return ["row_id": .uuid(UUID()), "body": .text("marker"), "n": .int(0), "tag": .text("marker")]
        case "facts":
            return ["id": .text("marker"), "body": .text("marker")]
        case "flagged":
            return ["row_id": .uuid(UUID()), "flags": .bitmap(0), "body": .text("marker"), "tag": .text("marker")]
        case "keyless":
            return ["row_id": .uuid(UUID()), "body": .text("marker"), "tag": .text("marker")]
        case "refs":
            return ["row_id": .uuid(UUID()), "ref": .uuid(UUID()), "tag": .text("marker")]
        default:
            return ["row_id": .text(UUID().uuidString), "v": .text("marker")]
        }
    }

    /// Subscribes to every event on `table`, runs `body`, inserts the marker row,
    /// and returns the changes delivered before the marker's insert, in order.
    func changes(
        on storage: SQLiteStorage, table: String, _ body: () async throws -> Void
    ) async throws -> [TableChange] {
        let stream = storage.observer.observe(table: table, events: [.insert, .update, .delete])
        try await body()
        let marker = markerValues(table)
        _ = try await storage.rowStore.insert(table: table, values: marker)
        var seen: [TableChange] = []
        for await change in stream {
            if change.event == .insert, marker.allSatisfy({ change.values?[$0.key] == $0.value }) {
                return seen
            }
            seen.append(change)
        }
        Issue.record("the marker insert on \(table) never reached the subscriber")
        return seen
    }

    /// The rows of `table` matching `predicate`, as `query` returns them.
    func stored(
        _ storage: SQLiteStorage, _ table: String, _ predicate: StoragePredicate
    ) async throws -> [[String: TypedValue]] {
        try await storage.rowStore.query(table: table, where: predicate, orderBy: [], limit: nil, offset: nil)
            .map(\.values)
    }

    func rowIDIs(_ table: String, _ key: UUID) -> StoragePredicate {
        .eq(Column(table: table, name: "row_id"), .uuid(key))
    }

    func tagIs(_ table: String, _ tag: String) -> StoragePredicate {
        .eq(Column(table: table, name: "tag"), .text(tag))
    }

    func factIDIs(_ id: String) -> StoragePredicate {
        .eq(Column(table: "facts", name: "id"), .text(id))
    }

    func insertItem(_ storage: SQLiteStorage, _ key: UUID, body: String, n: Int64, tag: String) async throws {
        _ = try await storage.rowStore.insert(
            table: "items",
            values: ["row_id": .uuid(key), "body": .text(body), "n": .int(n), "tag": .text(tag)])
    }

    /// Each update change carries the row `query` returns for its key.
    func expectEachChangeCarriesItsRow(
        _ updates: [TableChange], _ storage: SQLiteStorage, table: String
    ) async throws {
        for change in updates {
            let key = try #require(change.rowKey, "an update change came without a row key")
            let rows = try await stored(storage, table, rowIDIs(table, key))
            #expect(rows.count == 1, "\(table) \(key): one stored row, found \(rows.count)")
            #expect(change.values == rows.first,
                    "\(table) \(key): the change must carry the post-update row \(String(describing: rows.first)); carried \(String(describing: change.values))")
        }
    }
}
