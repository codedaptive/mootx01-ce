import PersistenceKit
import PersistenceKitSQLite

extension SQLiteBackend {

    func dropPackedAuditIndexes() throws {
        for drop in SQLiteSchema.auditDropPackedIndexesSQL {
            try connection.exec(drop)
        }
    }
}
