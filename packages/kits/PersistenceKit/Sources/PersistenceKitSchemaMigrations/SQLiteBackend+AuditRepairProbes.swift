import Foundation
import PersistenceKit
import PersistenceKitSQLite

extension SQLiteBackend {
    func auditRepairValidatedColumns() throws -> Set<String> {
        guard try auditRepairHasRow("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = '_storagekit_audit'") else {
            throw StorageError.invalidQuery(detail: "missing audit table _storagekit_audit")
        }
        let columns = try connection.prepare("PRAGMA table_info('_storagekit_audit')")
        defer { columns.finalize() }
        var names = Set<String>()
        while try columns.step() {
            if let name = columns.columnText(1) { names.insert(name) }
        }
        let missing = ["event_id", "hlc", "row_id"].filter { !names.contains($0) }
        guard missing.isEmpty else {
            throw StorageError.invalidQuery(detail: "_storagekit_audit missing required columns: \(missing.joined(separator: ", "))")
        }
        let packedSource = try connection.prepare("SELECT CASE WHEN \"hlc\" IS NULL THEN 'NULL' ELSE quote(\"hlc\") END FROM \"_storagekit_audit\" NOT INDEXED WHERE typeof(\"hlc\") != 'integer' ORDER BY rowid LIMIT 1")
        defer { packedSource.finalize() }
        if try packedSource.step() {
            throw StorageError.corruptStoredValue(table: "_storagekit_audit", column: "hlc", storedText: packedSource.columnText(0) ?? "NULL")
        }
        return names
    }

    func auditRepairChronologyIndexes() throws -> [String] {
        let indexes: [(name: String, columns: [String], ddl: String)] = [
            ("_storagekit_audit_chrono", ["physical_time", "logical_count", "node_id"], SQLiteSchema.auditHLCIndexSQL),
            ("_storagekit_audit_row_chrono", ["row_id", "physical_time", "logical_count", "node_id"], SQLiteSchema.auditIndexSQL),
        ]
        var rebuilt: [String] = []
        for index in indexes {
            let correctShape = try auditRepairIndexHasShape(index.name, columns: index.columns)
            let correctEntries = correctShape
                ? try auditRepairIndexEntriesMatch(index.name, columns: index.columns)
                : false
            if !correctEntries {
                try connection.exec("DROP INDEX IF EXISTS \"\(index.name)\"")
                try connection.exec(index.ddl)
                rebuilt.append(index.name)
            }
        }
        return rebuilt
    }
}
