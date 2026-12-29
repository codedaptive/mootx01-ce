import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

/// SQLite's insert resolver is actor-private, so its composite-key rule is
/// checked through a real store: a composite primary key whose first column is
/// not a UUID announces `RowKeyDerivation.compositeRowKey` (shared vectors V1, V3).
@Suite("SQLite composite primary key row keys", .persistenceScratchDirectory)
struct SQLiteCompositeRowKeyIntegrationTests {
    @Test func compositePrimaryKeyInsertDerivesSharedVector() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        try await storage.open(schema: SchemaDeclaration(kitID: "CompositeKit", version: 1, tables: [
            TableDeclaration(name: "texts", columns: [.text("a"), .text("b")], primaryKey: ["a", "b"]),
            TableDeclaration(name: "mixed", columns: [.int("a"), .text("b")], primaryKey: ["a", "b"]),
        ]))
        let rows: [(String, [String: TypedValue], String)] = [
            ("texts", ["a": .text("a:b"), "b": .text("c")], "f034aecf-4a88-53b0-ab87-312a99011d76"),
            ("mixed", ["a": .int(1), "b": .text("x")], "85a52f05-7496-5151-9298-78a7e5fa6bdc"),
        ]
        for (table, values, expected) in rows {
            let handle = try await storage.rowStore.insert(table: table, values: values)
            #expect(handle.key == UUID(uuidString: expected), "\(table) \(values) derives its shared vector")
        }
        await storage.close()
    }
}
