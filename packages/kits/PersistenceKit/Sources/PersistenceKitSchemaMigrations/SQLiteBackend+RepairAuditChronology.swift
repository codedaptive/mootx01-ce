import Foundation
import PersistenceKit
import PersistenceKitSQLite

extension SQLiteBackend {
    func repairAuditChronology(now: Date) throws -> AuditChronologyRepairReport {
        let columns = try auditRepairValidatedColumns()
        let eligible = ["physical_time", "logical_count", "node_id"].allSatisfy { columns.contains($0) }
            ? """
            ("physical_time" IS NULL OR "logical_count" IS NULL OR "node_id" IS NULL
             OR ("physical_time" = 0 AND "logical_count" = 0 AND "node_id" = 0 AND "hlc" != 0))
            """
            : "1"
        let additions = [
            ("reason", "TEXT"),
            ("physical_time", "INTEGER NOT NULL DEFAULT 0"),
            ("logical_count", "INTEGER NOT NULL DEFAULT 0"),
            ("node_id", "INTEGER NOT NULL DEFAULT 0"),
        ]
        for (name, declaration) in additions where !columns.contains(name) {
            try connection.exec("ALTER TABLE \"_storagekit_audit\" ADD COLUMN \"\(name)\" \(declaration)")
        }

        let count = try connection.prepare("SELECT COUNT(*) FROM \"_storagekit_audit\" NOT INDEXED WHERE \(eligible)")
        defer { count.finalize() }
        _ = try count.step()
        let rowsRepaired = count.columnInt64(0)
        count.finalize()

        let rebuilt = try auditRepairChronologyIndexes()
        for name in ["_storagekit_audit_row_hlc", "_storagekit_audit_hlc"] {
            if try auditRepairHasRow("SELECT 1 FROM sqlite_master WHERE type = 'index' AND name = '\(name)'") {
                try connection.exec("DROP INDEX \"\(name)\"")
            }
        }
        if rowsRepaired > 0 {
            try connection.exec("""
            UPDATE "_storagekit_audit" NOT INDEXED
            SET \(SQLiteSchema.auditPackedHLCSetSQL)
            WHERE \(eligible)
            """)
        }
        if try auditRepairHasRow("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = '_storagekit_migrations'"),
           try auditRepairHasRow("""
               SELECT 1 FROM "_storagekit_migrations" NOT INDEXED
               WHERE typeof("applied_at") = 'integer'
                  OR (typeof("applied_at") = 'text' AND "applied_at" = '1970-01-01T00:00:00.000Z')
               LIMIT 1
               """) {
            try normalizeLegacyMigrationTimestamps(now: now)
        }
        return AuditChronologyRepairReport(rowsRepaired: rowsRepaired, rebuiltIndexes: rebuilt)
    }

    func auditRepairHasRow(_ sql: String) throws -> Bool {
        let statement = try connection.prepare(sql)
        defer { statement.finalize() }
        return try statement.step()
    }

    func auditRepairIndexHasShape(_ name: String, columns: [String]) throws -> Bool {
        let list = try connection.prepare("PRAGMA index_list('_storagekit_audit')")
        defer { list.finalize() }
        var found = false
        while try list.step() {
            if list.columnText(1) == name {
                guard list.columnInt64(2) == 0, list.columnText(3) == "c",
                      list.columnInt64(4) == 0 else { return false }
                found = true
            }
        }
        guard found else { return false }
        let info = try connection.prepare("PRAGMA index_xinfo('\(name)')")
        defer { info.finalize() }
        var actual: [String] = []
        while try info.step() {
            if info.columnInt64(5) == 0 { continue }
            guard info.columnInt64(1) >= 0, info.columnInt64(3) == 0,
                  info.columnText(4) == "BINARY", let column = info.columnText(2) else { return false }
            actual.append(column)
        }
        return actual == columns
    }

    func auditRepairIndexEntriesMatch(_ name: String, columns: [String]) throws -> Bool {
        let projection = (["rowid"] + columns.map { "\"\($0)\"" }).joined(separator: ", ")
        let indexed = "SELECT \(projection) FROM \"_storagekit_audit\" INDEXED BY \"\(name)\""
        let table = "SELECT \(projection) FROM \"_storagekit_audit\" NOT INDEXED"
        if try auditRepairHasRow("SELECT 1 FROM (\(indexed) EXCEPT \(table)) LIMIT 1") { return false }
        return try !auditRepairHasRow("SELECT 1 FROM (\(table) EXCEPT \(indexed)) LIMIT 1")
    }
}
