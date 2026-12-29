// The fixture row helpers of SchemaV24IndexDropIntegrationTests: storage opens,
// the v23 declaration, the seeded rows and their snapshot.
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitPostgreSQL
import Testing

extension SchemaV24IndexDropIntegrationTests {
    typealias Rows = [String: [[String: TypedValue]]]
    private static let now = Date(timeIntervalSince1970: 1_700_000_000)

    // This index-drop fixture uses the current table layout; historical indices
    // are built separately. No ladder is supplied while stamping the estate.
    var schema23: SchemaDeclaration {
        let current = LocusKitSchema.schema
        return SchemaDeclaration(kitID: "LocusKit", version: 23,
                                 tables: current.tables, indices: current.indices)
    }

    func sqlite(_ url: URL) throws -> SQLiteStorage {
        try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url)))
    }

    func postgres(_ url: String) -> PostgreSQLStorage {
        PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: url)))
    }

    func withStorage(_ storage: any Storage,
                     _ body: (any Storage) async throws -> Void) async throws {
        do {
            try await body(storage)
            await storage.close()
        } catch {
            await storage.close()
            throw error
        }
    }

    /// Every non-null fixture value is explicit or a declared default. Several
    /// distinct rows exercise active debt, settled vectors and tombstones.
    func seed(_ storage: any Storage) async throws {
        for (tableName, count) in [("drawers", 3), ("kg_facts", 2)] {
            let table = try #require(LocusKitSchema.schema.tables.first { $0.name == tableName })
            for index in 0..<count {
                var row: [String: TypedValue] = [:]
                for column in table.columns {
                    if column.nullable { row[column.name] = .null }
                    else if let value = column.defaultValue { row[column.name] = value }
                    else {
                        switch column.type {
                        case .text: row[column.name] = .text("")
                        case .int: row[column.name] = .int(0)
                        case .bitmap: row[column.name] = .bitmap(0)
                        case .timestamp: row[column.name] = .timestamp(Self.now)
                        default: throw FixtureError.unexpectedColumn
                        }
                    }
                }
                row["id"] = .text("00000000-0000-4000-8000-00000000000\(index)")
                if tableName == "drawers" {
                    row["content"] = .text(["first drawer — é", "second drawer", "retired drawer"][index])
                    row["parent_node_id"] = .text("00000000-0000-4000-8000-000000000010")
                    row["addedBy"] = .text("v23-fixture")
                    row["embeddingModelID"] = .text("fixture-v1")
                    if index == 1 { row["operationalBitmap"] = .bitmap(134217728) }
                    if index == 2 { row["tombstonedAt"] = .timestamp(Self.now) }
                } else {
                    row["subject"] = .text(["sky", "sun"][index])
                    row["predicate"] = .text("is")
                    row["object"] = .text(["blue", "bright"][index])
                    row["sourceDrawerID"] = .text("00000000-0000-4000-8000-000000000000")
                    row["evidenceQuote"] = .text(["blue sky", "bright sun"][index])
                    if index == 1 {
                        row["adjectiveBitmap"] = .bitmap(16)
                        row["operationalBitmap"] = .bitmap(16384)
                    }
                }
                _ = try await storage.rowStore.insert(table: tableName, values: row)
            }
        }
        _ = try await storage.rowStore.insert(table: "manifest", values: [
            "key": .text("v24-fixture"), "value": .text("keep me — é"),
        ])
    }

    func snapshot(_ storage: any Storage) async throws -> Rows {
        var rows: Rows = [:]
        for table in LocusKitSchema.schema.tables {
            let order = table.primaryKey.map { OrderClause(column: Column(table: table.name, name: $0)) }
            rows[table.name] = try await storage.rowStore.query(
                table: table.name, where: nil, orderBy: order, limit: nil, offset: nil).map(\.values)
        }
        return rows
    }

    func requirePopulated(_ rows: Rows) throws {
        #expect(rows["drawers"]?.count == 3)
        #expect(rows["kg_facts"]?.count == 2)
        #expect(rows["manifest"] == [["key": .text("v24-fixture"), "value": .text("keep me — é")]])
        let drawers = try #require(rows["drawers"])
        #expect(drawers.map { $0["content"] } == [.text("first drawer — é"), .text("second drawer"), .text("retired drawer")])
        let facts = try #require(rows["kg_facts"])
        #expect(facts.map { $0["object"] } == [.text("blue"), .text("bright")])
    }

    private enum FixtureError: Error { case unexpectedColumn }
}
