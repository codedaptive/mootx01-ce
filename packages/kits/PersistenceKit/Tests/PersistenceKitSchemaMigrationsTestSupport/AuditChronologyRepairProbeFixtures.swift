import PersistenceKitSchemaMigrations
import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteConfig
@testable import PersistenceKitSQLite
import SQLCipher

extension AuditRepairFixtures {


    static func scalarValue(_ connection: SQLiteConnection, _ sql: String) throws -> Int64 {
        let stmt = try connection.prepare(sql)
        defer { stmt.finalize() }
        guard try stmt.step() else { return 0 }
        return stmt.columnInt64(0)
    }

    static func textRows(_ connection: SQLiteConnection, _ sql: String, column: Int32 = 0) throws -> [String] {
        let stmt = try connection.prepare(sql)
        defer { stmt.finalize() }
        var rows: [String] = []
        while try stmt.step() {
            rows.append(stmt.columnText(column) ?? "")
        }
        return rows
    }

    static func splitValues(_ connection: SQLiteConnection, _ row: UUID) throws -> [Int64] {
        let stmt = try connection.prepare(
            "SELECT physical_time, logical_count, node_id FROM \"_storagekit_audit\" WHERE row_id = '\(row.uuidString)'")
        defer { stmt.finalize() }
        guard try stmt.step() else { return [] }
        return [stmt.columnInt64(0), stmt.columnInt64(1), stmt.columnInt64(2)]
    }

    static func storedHLCQuote(_ connection: SQLiteConnection, _ row: UUID) throws -> String {
        try textRows(connection, "SELECT quote(\"hlc\") FROM \"_storagekit_audit\" NOT INDEXED WHERE \"row_id\" = '\(row.uuidString)'").first ?? ""
    }

    static func tableRowCount(_ connection: SQLiteConnection, _ row: UUID, matching predicate: String) throws -> Int64 {
        try scalarValue(connection, "SELECT COUNT(*) FROM \"_storagekit_audit\" NOT INDEXED WHERE \"row_id\" = '\(row.uuidString)' AND \(predicate)")
    }

    static func integrityResult(_ connection: SQLiteConnection) throws -> String {
        try textRows(connection, "PRAGMA integrity_check").joined(separator: "\n")
    }

    static func indexProjection(_ index: String) -> String {
        index == chronoIndexName
            ? "rowid, physical_time, logical_count, node_id"
            : "rowid, row_id, physical_time, logical_count, node_id"
    }

    static func indexedSelect(_ index: String) -> String {
        "SELECT \(indexProjection(index)) FROM \"_storagekit_audit\" INDEXED BY \"\(index)\""
    }

    static func mismatchCount(_ connection: SQLiteConnection, index: String) throws -> Int64 {
        let indexed = indexedSelect(index)
        let table = "SELECT \(indexProjection(index)) FROM \"_storagekit_audit\" NOT INDEXED"
        let forward = try scalarValue(connection, "SELECT COUNT(*) FROM (\(indexed) EXCEPT \(table))")
        let backward = try scalarValue(connection, "SELECT COUNT(*) FROM (\(table) EXCEPT \(indexed))")
        return forward + backward
    }

    static func planDetails(_ connection: SQLiteConnection, _ select: String) throws -> [String] {
        try textRows(connection, "EXPLAIN QUERY PLAN \(select)", column: 3)
    }

    static func usesCoveringIndex(_ connection: SQLiteConnection, _ index: String) throws -> Bool {
        let plan = try planDetails(connection, indexedSelect(index))
        return plan.contains { $0.contains("COVERING INDEX \(index)") }
    }

    static func writeProbe(_ storage: SQLiteStorage, observer: SQLiteConnection) async throws -> WriteProbe {
        let connection = await storage.backend.connection
        let handle = try #require(connection.handle, "the repair connection has no handle")
        let dataVersion = try scalarValue(observer, "PRAGMA data_version")
        let schemaVersion = try scalarValue(observer, "PRAGMA schema_version")
        return WriteProbe(
            totalChanges: Int64(sqlite3_total_changes(handle)),
            dataVersion: dataVersion,
            schemaVersion: schemaVersion)
    }

    static func repairFailure(_ storage: SQLiteStorage, now: Date) async -> (any Error)? {
        do {
            _ = try await repairAuditChronology(of: storage, admission: mintSchemaUpgradeAdmission(), now: now)
            return nil
        } catch {
            return error
        }
    }

    static func auditEvent(row: UUID, hlc: HLC) -> AuditEvent {
        AuditEvent(
            estateUuid: UUID(),
            rowId: row,
            hlc: hlc,
            verb: "insert",
            beforeBitmaps: nil,
            afterBitmaps: (1, 2, 3),
            beforeLatticeAnchor: nil,
            afterLatticeAnchor: LatticeAnchor(udcCode: 0),
            actor: "tester"
        )
    }
}
