// InMemoryRowStoreSortOrderTests.swift
//
// RowStore InMemory ORDER BY uses the dataset sort order (PERSISTENCEKIT_SPEC
// I-26, B-4). NaN, -0.0 and mixed types in one column sort deterministically.
// Every value in the column is distinct, so no tie decides the order. A
// negative limit means no limit, and the query returns every row.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing

@Suite("InMemory RowStore ORDER BY: the dataset sort order, and a negative limit")
struct InMemoryRowStoreSortOrderTests {

    /// The column values in the expected ascending order, with the row label
    /// each is stored under.
    private static let expectedAscending: [(String, TypedValue)] = [
        ("null", .null),
        ("true", .bool(true)),
        ("neg-inf", .float(-.infinity)),
        ("neg-zero", .float(-0.0)),
        ("pos-zero", .float(0.0)),
        ("int-1", .int(1)),
        ("float-2.5", .float(2.5)),
        ("int-3", .int(3)),
        ("pos-inf", .float(.infinity)),
        ("nan", .float(.nan)),
        ("text-a", .text("a")),
        ("text-b", .text("b")),
    ]

    private func storageWithRows() async throws -> InMemoryStorage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "RowOrderTestKit",
            version: 1,
            tables: [TableDeclaration(
                name: "items",
                // InMemory stores any TypedValue whatever the declared type.
                columns: [.text("label"), .float("v", nullable: true)],
                primaryKey: ["label"])]))
        let rows = Self.expectedAscending
        // Scrambled insert order: a stride through the list.
        for i in 0..<rows.count {
            let (label, value) = rows[(i * 5) % rows.count]
            _ = try await storage.rowStore.insert(table: "items", values: ["label": .text(label), "v": value])
        }
        return storage
    }

    private func labels(_ storage: InMemoryStorage, _ direction: OrderDirection, limit: Int?) async throws -> [String] {
        let rows = try await storage.rowStore.query(
            table: "items", where: nil,
            orderBy: [OrderClause(column: Column(table: "items", name: "v"), direction: direction)],
            limit: limit, offset: nil)
        return rows.map { row in
            if case .text(let s)? = row["label"] { return s }
            Issue.record("row without a text label")
            return ""
        }
    }

    @Test func orderByIsTheDatasetSortOrder() async throws {
        let storage = try await storageWithRows()
        let want = Self.expectedAscending.map(\.0)
        #expect(try await labels(storage, .ascending, limit: nil) == want)
        #expect(try await labels(storage, .descending, limit: nil) == Array(want.reversed()))
        #expect(try await labels(storage, .ascending, limit: 3) == Array(want.prefix(3)))
    }

    @Test func negativeLimitMeansNoLimit() async throws {
        let storage = try await storageWithRows()
        let want = Self.expectedAscending.map(\.0)
        #expect(try await labels(storage, .ascending, limit: -1) == want)
        #expect(try await labels(storage, .ascending, limit: -7) == want)
    }
}
