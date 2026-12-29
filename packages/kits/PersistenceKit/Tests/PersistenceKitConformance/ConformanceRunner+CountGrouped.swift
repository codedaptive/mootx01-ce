import Foundation
import PersistenceKit
import Testing

extension ConformanceRunner {
    public func countGroupedFixtures() async throws {
        let columns: [ColumnDeclaration] = [.uuid("id"), .text("parent", nullable: true), .int("n")]
        let schema = SchemaDeclaration(kitID: "ConformanceGroupedKit", version: 1, tables: [
            TableDeclaration(name: "grouped_items", columns: columns, primaryKey: ["id"]),
            TableDeclaration(name: "grouped_empty", columns: columns, primaryKey: ["id"]),
            TableDeclaration(name: "grouped_forms", columns: columns, primaryKey: ["id"]),
        ])
        let storage = try await factory()
        try await storage.open(schema: schema)
        defer { Task { await storage.close() } }

        let rows: [(Int64, TypedValue)] = [
            (1, .text("ABC")), (2, .text("abc")), (3, .text("abd")), (4, .null),
            (5, .text("B")), (6, .text("É")), (7, .text("é")),
        ]
        for (n, parent) in rows {
            _ = try await storage.rowStore.insert(
                table: "grouped_items", values: ["id": .uuid(UUID()), "parent": parent, "n": .int(n)])
        }
        let forms: [(Int64, String)] = [(1, "e\u{0301}"), (2, "\u{00E9}"), (3, "\u{00E9}")]
        for (n, parent) in forms {
            _ = try await storage.rowStore.insert(
                table: "grouped_forms", values: ["id": .uuid(UUID()), "parent": .text(parent), "n": .int(n)])
        }

        let vectors: [(String, String, GroupKey, StoragePredicate?, [RowGroupCount])] = [
            ("V1", "grouped_items", .column("parent"), nil, [
                RowGroupCount(key: nil, count: 1), RowGroupCount(key: "ABC", count: 1),
                RowGroupCount(key: "B", count: 1), RowGroupCount(key: "abc", count: 1),
                RowGroupCount(key: "abd", count: 1), RowGroupCount(key: "É", count: 1),
                RowGroupCount(key: "é", count: 1),
            ]),
            ("V2", "grouped_items", .asciiLowercased("parent"), nil, [
                RowGroupCount(key: nil, count: 1), RowGroupCount(key: "abc", count: 2),
                RowGroupCount(key: "abd", count: 1), RowGroupCount(key: "b", count: 1),
                RowGroupCount(key: "É", count: 1), RowGroupCount(key: "é", count: 1),
            ]),
            ("V3", "grouped_items", .asciiLowercased("parent"),
             .lt(Column(table: "grouped_items", name: "n"), .int(4)), [
                RowGroupCount(key: "abc", count: 2), RowGroupCount(key: "abd", count: 1),
             ]),
            ("V6", "grouped_empty", .column("parent"), nil, []),
        ]
        for (label, table, groupBy, predicate, expected) in vectors {
            let result = try await storage.rowStore.countGrouped(table: table, groupBy: groupBy, where: predicate)
            #expect(result == expected, "\(backendName): \(label)")
        }

        for groupBy: GroupKey in [.column("missing"), .asciiLowercased("missing")] {
            await #expect(throws: StorageError.undeclaredColumn(table: "grouped_items", column: "missing"),
                          "\(backendName): V4 \(groupBy)") {
                _ = try await storage.rowStore.countGrouped(table: "grouped_items", groupBy: groupBy, where: nil)
            }
        }
        await #expect(throws: StorageError.undeclaredColumn(table: "grouped_missing", column: "parent"),
                      "\(backendName): V7") {
            _ = try await storage.rowStore.countGrouped(table: "grouped_missing", groupBy: .column("parent"), where: nil)
        }
        for groupBy: GroupKey in [.column("parent"), .asciiLowercased("parent")] {
            let result = try await storage.rowStore.countGrouped(table: "grouped_forms", groupBy: groupBy, where: nil)
            #expect(result.map { $0.key.map { Array($0.utf8) } } == [[0x65, 0xCC, 0x81], [0xC3, 0xA9]],
                    "\(backendName): V8 keys \(groupBy)")
            #expect(result.map(\.count) == [1, 2], "\(backendName): V8 counts \(groupBy)")
        }
        let error = await #expect(throws: StorageError.self, "\(backendName): V5") {
            _ = try await storage.rowStore.countGrouped(table: "grouped_items", groupBy: .column("n"), where: nil)
        }
        if case .typeMismatch(let column, let expected, _) = error {
            #expect(column == "n", "\(backendName): V5 column")
            #expect(expected == .text, "\(backendName): V5 expected type")
        } else {
            Issue.record("\(backendName): V5 expected typeMismatch, got \(String(describing: error))")
        }
    }
}
