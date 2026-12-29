import PersistenceKit
import PersistenceKitSQLite

extension SQLiteBackend {

    func addAuditHLCColumnsAndBackfill() throws {
        guard try mainHasBaseTable("_storagekit_audit") else { return }
        var addedHLCColumns = false
        for column in ["physical_time", "logical_count", "node_id"] {
            if try columnExists(table: "_storagekit_audit", column: column) { continue }
            try connection.exec("""
                ALTER TABLE "_storagekit_audit" ADD COLUMN \(SQLQuoting.identifier(column)) INTEGER NOT NULL DEFAULT 0
                """)
            addedHLCColumns = true
        }
        if addedHLCColumns {
            try connection.exec("""
                DROP INDEX IF EXISTS "_storagekit_audit_row_chrono";
                DROP INDEX IF EXISTS "_storagekit_audit_chrono";
            """)
        }
        try connection.exec(SQLiteSchema.auditBackfillFullHLCSQL)
    }
}
