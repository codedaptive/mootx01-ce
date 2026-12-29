import PersistenceKitSchemaMigrations
@testable import LocusKitSchemaMigrations
import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

extension SchemaUpgradeTests {

    private static let schema21 = SchemaDeclaration(
        kitID: "LocusKit",
        version: 21,
        tables: [TableDeclaration(name: "kg_facts",
            columns: LocusKitSchema.kgFactsTable.columns.filter { $0.name != "template_bitmap" },
            primaryKey: ["id"],
            generatedColumns: [
                GeneratedColumn(
                    name: "g_state_cluster",
                    type: .int,
                    expression: .bitAnd(.column("adjectiveBitmap"), .literal(0x3F))
                ),
            ])]
    )

    @Test("a populated schema-21 estate lands at the current version with template_bitmap 0 on every fact")
    func schema21LandsAtCurrent() async throws {
        let url = TestStorage.tempURL()
        do {
            let stamp = TestStorage.sqlite(url)
            try await stamp.open(schema: Self.schema21)
            #expect(!(await columnsExist(stamp, table: "kg_facts", columns: ["template_bitmap"])))
            var values: [String: TypedValue] = [:]
            for column in Self.schema21.tables[0].columns {
                if column.nullable { values[column.name] = .null }
                else if let value = column.defaultValue { values[column.name] = value }
                else {
                    switch column.type {
                    case .timestamp: values[column.name] = .text("2024-01-01T00:00:00Z")
                    case .bitmap: values[column.name] = .bitmap(0)
                    case .int: values[column.name] = .int(0)
                    default: values[column.name] = .text("")
                    }
                }
            }
            for (key, value) in ["id": "f-v21-1", "subject": "sky", "predicate": "is", "object": "blue"] {
                values[key] = .text(value)
            }
            _ = try await stamp.rowStore.insert(table: "kg_facts", values: values)
            await stamp.close()
        }
        #expect(LocusKitSchema.upgradePath(storedVersion: 21) == .upgrade(from: 21))
        let storage = TestStorage.sqlite(url)
        let upgrade = try await upgradeLocusKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission(),
            resolveForeignKey: MigrationResolver(resolve: KGFactIdentityBackfillTests.nullResolver))
        #expect(upgrade == LocusKitSchemaUpgradeReport(storedVersion: 21, reachedVersion: 25,
            hopsApplied: [22, 23, 24, 25], identityBackfill: nil))
        #expect(try await storage.currentSchemaVersion(for: "LocusKit") == LocusKitSchema.version)
        let row = try #require(try await storage.rowStore.query(
            table: "kg_facts", where: nil, orderBy: [], limit: nil, offset: nil).first)
        #expect(row["id"] == .some(.text("f-v21-1")))
        #expect(row["template_bitmap"] == .some(.bitmap(0)) || row["template_bitmap"] == .some(.int(0)))
        await storage.close()
    }
}
