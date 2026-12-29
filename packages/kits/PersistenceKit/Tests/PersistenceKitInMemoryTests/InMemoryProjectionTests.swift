// InMemoryProjectionTests.swift
//
// An empty projection list is a full read, as `nil` is, on every backend
// (PERSISTENCEKIT_SPEC I-1 and C-1; S-171). These cases pin the InMemory row
// store to that answer, the one the SQLite and PostgreSQL row stores give. A
// non-empty list returns exactly the named columns.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory

@Suite("InMemory projected reads: an empty list is a full read")
struct InMemoryProjectionTests {

    private static let schema = SchemaDeclaration(
        kitID: "InMemoryProjectionTests",
        version: 1,
        tables: [
            TableDeclaration(
                name: "items",
                columns: [.uuid("row_id"), .text("label"), .int("n", nullable: true)],
                primaryKey: ["row_id"]
            )
        ]
    )

    private static let allColumns: Set<String> = ["row_id", "label", "n"]

    /// An open InMemory store holding one row with every declared column set.
    private func seededStorage() async throws -> InMemoryStorage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory
        ))
        try await storage.open(schema: Self.schema)
        _ = try await storage.rowStore.insert(table: "items", values: [
            "row_id": .uuid(UUID()),
            "label": .text("a"),
            "n": .int(7),
        ])
        return storage
    }

    @Test func projectionEmptyListReturnsEveryColumn() async throws {
        let storage = try await seededStorage()
        let rows = try await storage.rowStore.query(
            table: "items", where: nil, orderBy: [], limit: nil, offset: nil, columns: [])
        #expect(rows.count == 1)
        let row = try #require(rows.first)
        #expect(Set(row.values.keys) == Self.allColumns, "the empty list reads every declared column")
        #expect(row["label"] == .text("a"))
        #expect(row["n"] == .int(7))
    }

    @Test func projectionNilListReturnsEveryColumn() async throws {
        let storage = try await seededStorage()
        let rows = try await storage.rowStore.query(
            table: "items", where: nil, orderBy: [], limit: nil, offset: nil, columns: nil)
        #expect(rows.count == 1)
        let row = try #require(rows.first)
        #expect(Set(row.values.keys) == Self.allColumns, "the nil projection reads every declared column")
    }

    @Test func projectionNamedListReturnsOnlyTheNamedColumns() async throws {
        let storage = try await seededStorage()
        let rows = try await storage.rowStore.query(
            table: "items", where: nil, orderBy: [], limit: nil, offset: nil, columns: ["label"])
        #expect(rows.count == 1)
        let row = try #require(rows.first)
        #expect(Set(row.values.keys) == ["label"])
        #expect(row["label"] == .text("a"))
    }

    @Test func projectionEmptyListSkipCorruptReturnsEveryColumn() async throws {
        let storage = try await seededStorage()
        let result = try await storage.rowStore.querySkipCorrupt(
            table: "items", where: nil, orderBy: [], limit: nil, offset: nil, columns: [])
        #expect(result.skipped == 0)
        #expect(result.rows.count == 1)
        let row = try #require(result.rows.first)
        #expect(Set(row.values.keys) == Self.allColumns, "the lenient scan reads every declared column for []")
    }
}
