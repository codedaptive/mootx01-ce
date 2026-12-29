@testable import LocusKitSchemaMigrations
import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

@Suite("Schema upgrade gate: value only")
struct SchemaUpgradeGateTests {

    @Test("schema 24 declares the debt index drop hop")
    func schemaVersionIsTwentyFourWithDebtIndexDropHop() throws {
        let migrations = locusKitSchemaLadder
        let hop = try #require(migrations.first { $0.toVersion == 24 })
        #expect(hop.fromVersion == 23)
        #expect(hop.toVersion == 24)
        #expect(hop.operations.count == 3)
        let droppedNames = hop.operations.compactMap { operation -> String? in
            guard case let .dropIndex(name) = operation else { return nil }
            return name
        }
        #expect(droppedNames == [
            "idx_drawers_span_debt",
            "idx_kg_facts_vector_debt",
            "idx_kg_facts_vector_holders",
        ])
    }

    @Test("schema 25 adds the snapshot HLC columns in order")
    func schemaVersionIsTwentyFiveWithSnapshotHLCHop() throws {
        #expect(LocusKitSchema.version == 25)
        #expect(LocusKitSchema.supportedUpgradeFloor == 10)
        let migrations = locusKitSchemaLadder
        #expect(migrations.count == 7)
        let hop = try #require(migrations.last)
        #expect(hop.fromVersion == 24)
        #expect(hop.toVersion == 25)
        #expect(hop.operations.count == 3)
        let columns = hop.operations.compactMap { operation -> ColumnDeclaration? in
            guard case let .addColumn(table, column) = operation, table == "snapshot_registry" else { return nil }
            return column
        }
        #expect(columns.map(\.name) == ["physical_time", "logical_count", "node_id"])
        for column in columns {
            #expect(column.type == .int)
            #expect(column.nullable == false)
            #expect(column.defaultValue == .int(0))
        }
    }

    @Test("upgradePath refuses every version but fresh, floor and current")
    func upgradePathGate() {
        #expect(LocusKitSchema.upgradePath(storedVersion: 0) == .fresh)
        #expect(LocusKitSchema.upgradePath(storedVersion: 10) == .upgrade(from: 10))
        #expect(LocusKitSchema.upgradePath(storedVersion: 19) == .upgrade(from: 19))
        #expect(LocusKitSchema.upgradePath(storedVersion: 20) == .upgrade(from: 20))
        #expect(LocusKitSchema.upgradePath(storedVersion: 21) == .upgrade(from: 21))
        #expect(LocusKitSchema.upgradePath(storedVersion: 22) == .upgrade(from: 22))
        #expect(LocusKitSchema.upgradePath(storedVersion: 23) == .upgrade(from: 23))
        #expect(LocusKitSchema.upgradePath(storedVersion: 24) == .upgrade(from: 24))
        #expect(LocusKitSchema.upgradePath(storedVersion: 25) == .current)
        for found in [1, 9] + Array(11...18) + [26] {
            #expect(LocusKitSchema.upgradePath(storedVersion: found) == .unsupported(found: found))
        }
    }
}
