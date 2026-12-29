import PersistenceKit
import PersistenceKitSQLite

extension SQLiteBackend {

    func addAuditReasonIfAbsent() throws {
        let table = "_storagekit_audit"
        guard try mainHasBaseTable(table), try !columnExists(table: table, column: "reason") else { return }
        try connection.exec("ALTER TABLE \(SQLQuoting.identifier(table)) ADD COLUMN \"reason\" TEXT")
    }
}
