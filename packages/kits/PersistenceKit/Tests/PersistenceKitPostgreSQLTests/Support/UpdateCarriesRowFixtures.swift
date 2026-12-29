// UpdateCarriesRowFixtures.swift
//
// The rolled-back error, schema, storage, change collection, predicates and row expectation
// of PostgreSQLUpdateCarriesRowTests (PostgreSQLUpdateCarriesRowTests.swift).

import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

/// The error a rolled-back transaction block throws.
struct PGUpdateCarriesRowRolledBack: Error {}

extension PostgreSQLUpdateCarriesRowTests {
    static let schema = SchemaDeclaration(
        kitID: "PostgreSQLUpdateCarriesRow",
        version: 1,
        tables: [
            TableDeclaration(
                name: "items",
                columns: [.uuid("id"), .text("body"), .int("n"), .text("tag")],
                primaryKey: ["id"]),
            TableDeclaration(
                name: "facts",
                columns: [.text("id"), .text("body")],
                primaryKey: ["id"]),
            TableDeclaration(
                name: "flagged",
                columns: [.uuid("id"), .bitmap("flags"), .text("body"), .text("tag")],
                primaryKey: ["id"],
                generatedColumns: [
                    GeneratedColumn(name: "low", type: .int, expression: .bitAnd(.column("flags"), .literal(0xF))),
                ]),
        ])

    /// Runs `body` on a storage opened on the case's own database and closes it on
    /// every path. A missing database fails the case through `#require`.
    func withLiveStorage(_ body: (PostgreSQLStorage) async throws -> Void) async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .postgresql(connectionString: url, poolSize: 2),
            cacheConfig: .disabled))
        do {
            try await storage.open(schema: Self.schema)
            try await body(storage)
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }

    /// A row of `table` no case writes otherwise; its insert ends a case's changes.
    func markerValues(_ table: String) -> [String: TypedValue] {
        switch table {
        case "items":
            return ["id": .uuid(UUID()), "body": .text("marker"), "n": .int(0), "tag": .text("marker")]
        case "facts":
            return ["id": .text("marker"), "body": .text("marker")]
        case "flagged":
            return ["id": .uuid(UUID()), "flags": .bitmap(0), "body": .text("marker"), "tag": .text("marker")]
        default:
            return ["row_id": .uuid(UUID()), "name": .text("marker"), "v": .text("marker")]
        }
    }

    /// Subscribes to every event on `table`, runs `body`, inserts the marker row,
    /// and returns the changes delivered before the marker's insert, in order.
    func changes(
        on storage: PostgreSQLStorage, table: String, _ body: () async throws -> Void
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
        Issue.record("the stream on \(table) ended before its marker insert reached the subscriber")
        return seen
    }

    /// The rows of `table` matching `predicate`, as `query` returns them.
    func stored(
        _ storage: PostgreSQLStorage, _ table: String, _ predicate: StoragePredicate
    ) async throws -> [[String: TypedValue]] {
        try await storage.rowStore.query(table: table, where: predicate, orderBy: [], limit: nil, offset: nil)
            .map(\.values)
    }

    func idIs(_ key: UUID) -> StoragePredicate {
        .eq(Column(table: "items", name: "id"), .uuid(key))
    }

    func tagIs(_ tag: String) -> StoragePredicate {
        .eq(Column(table: "items", name: "tag"), .text(tag))
    }

    func factIDIs(_ id: String) -> StoragePredicate {
        .eq(Column(table: "facts", name: "id"), .text(id))
    }

    func insertItem(_ rows: any RowStore, _ key: UUID, body: String, n: Int64, tag: String) async throws {
        _ = try await rows.insert(
            table: "items", values: ["id": .uuid(key), "body": .text(body), "n": .int(n), "tag": .text(tag)])
    }

    /// Each update change carries the row `query` returns for its key.
    func expectEachChangeCarriesItsRow(_ updates: [TableChange], _ storage: PostgreSQLStorage) async throws {
        for change in updates {
            let key = try #require(change.rowKey, "an update change came without a row key")
            let rows = try await stored(storage, "items", idIs(key))
            #expect(rows.count == 1, "\(key): one stored row, found \(rows.count)")
            #expect(change.values == rows.first,
                    "\(key): the change must carry the post-update row \(String(describing: rows.first)); carried \(String(describing: change.values))")
        }
    }
}
