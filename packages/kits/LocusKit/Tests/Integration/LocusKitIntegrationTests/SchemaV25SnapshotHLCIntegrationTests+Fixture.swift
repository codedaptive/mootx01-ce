import Foundation
import LocusKit
import PersistenceKit

extension SchemaV25SnapshotHLCIntegrationTests {
    // Pin the old table independently of PersistenceKit's evolving declaration.
    var schema24: SchemaDeclaration {
        let current = LocusKitSchema.schema
        let registry = TableDeclaration(name: "snapshot_registry", columns: [
            .text("snapshot_id"), .hlc("hlc"), .text("label", nullable: true), .timestamp("created_at"),
        ], primaryKey: ["snapshot_id"])
        return SchemaDeclaration(kitID: "LocusKit", version: 24,
            tables: current.tables.map { $0.name == "snapshot_registry" ? registry : $0 },
            indices: current.indices)
    }

    // Pin the future order independently: migrated databases append these columns.
    func futureSchema(version: Int) -> SchemaDeclaration {
        let current = LocusKitSchema.schema
        let registry = TableDeclaration(name: "snapshot_registry", columns: [
            .text("snapshot_id"), .hlc("hlc"),
            ColumnDeclaration(name: "physical_time", type: .int, defaultValue: .int(0)),
            ColumnDeclaration(name: "logical_count", type: .int, defaultValue: .int(0)),
            ColumnDeclaration(name: "node_id", type: .int, defaultValue: .int(0)),
            .text("label", nullable: true), .timestamp("created_at"),
        ], primaryKey: ["snapshot_id"])
        return SchemaDeclaration(kitID: "LocusKit", version: version,
            tables: current.tables.map { $0.name == "snapshot_registry" ? registry : $0 },
            indices: current.indices)
    }

    var inserts: [String] {
        ["INSERT INTO snapshot_registry (snapshot_id, hlc, label, created_at) VALUES ('a', 101, 'first', '2020-01-01T00:00:00Z')",
         "INSERT INTO snapshot_registry (snapshot_id, hlc, label, created_at) VALUES ('b', 202, NULL, '2021-02-02T00:00:00Z')",
         "INSERT INTO snapshot_registry (snapshot_id, hlc, label, created_at) VALUES ('c', 303, 'third', '2022-03-03T00:00:00Z')"]
    }
    var rowsSQL: String {
        "SELECT snapshot_id || '|' || CAST(hlc AS TEXT) || '|' || COALESCE(label, '<null>') || '|' || CAST(created_at AS TEXT) FROM snapshot_registry ORDER BY snapshot_id"
    }
    var expectedRowsSQL: String {
        "SELECT snapshot_id FROM snapshot_registry WHERE " +
        "(snapshot_id = 'a' AND hlc = 101 AND label = 'first' AND created_at = '2020-01-01T00:00:00Z') OR " +
        "(snapshot_id = 'b' AND hlc = 202 AND label IS NULL AND created_at = '2021-02-02T00:00:00Z') OR " +
        "(snapshot_id = 'c' AND hlc = 303 AND label = 'third' AND created_at = '2022-03-03T00:00:00Z') ORDER BY snapshot_id"
    }
    var zerosSQL: String {
        "SELECT snapshot_id FROM snapshot_registry WHERE physical_time = 0 AND logical_count = 0 AND node_id = 0 ORDER BY snapshot_id"
    }
    var sqliteColumnsSQL: String {
        "SELECT name || '|' || lower(type) || '|' || \"notnull\" || '|' || dflt_value FROM pragma_table_info('snapshot_registry') WHERE name IN ('physical_time', 'logical_count', 'node_id') ORDER BY name"
    }
    var sqliteColumns: [String] {
        ["logical_count|integer|1|0", "node_id|integer|1|0", "physical_time|integer|1|0"]
    }
    var postgresColumnsSQL: String {
        "SELECT column_name || '|' || CASE WHEN data_type IN ('integer', 'bigint') THEN 'int' ELSE data_type END || '|' || is_nullable || '|' || split_part(column_default, '::', 1) FROM information_schema.columns WHERE table_schema = 'moot' AND table_name = 'snapshot_registry' AND column_name IN ('physical_time', 'logical_count', 'node_id') ORDER BY column_name"
    }
    var postgresColumns: [String] {
        ["logical_count|int|NO|0", "node_id|int|NO|0", "physical_time|int|NO|0"]
    }
    func postgresSQL(_ sql: String) -> String {
        sql.replacingOccurrences(of: "snapshot_registry", with: "moot.snapshot_registry")
    }
}
