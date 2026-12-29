import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SQLCipher

package func tableExistsTxSchema(
    version: Int = 1,
    tables: [TableDeclaration] = [TableDeclaration(name: "t", columns: [.text("id"), .int("n")], primaryKey: ["id"])],
    indices: [IndexDeclaration] = [],
    migrations: [Migration] = []
) -> SchemaDeclaration {
    SchemaDeclaration(kitID: "tx", version: version, tables: tables, indices: indices, migrations: migrations)
}

package func catalogType(named name: String, at url: URL) throws -> String? {
    var db: OpaquePointer?
    let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil)
    defer { sqlite3_close(db) }
    guard rc == SQLITE_OK, let db else {
        throw StorageError.backendError(underlying: "catalog open failed: \(rc)")
    }
    var statement: OpaquePointer?
    guard sqlite3_prepare_v2(db, "SELECT type FROM sqlite_master WHERE name = '\(name)'", -1, &statement, nil) == SQLITE_OK else {
        throw StorageError.backendError(underlying: "catalog prepare failed")
    }
    defer { sqlite3_finalize(statement) }
    guard sqlite3_step(statement) == SQLITE_ROW, let kind = sqlite3_column_text(statement, 0) else {
        return nil
    }
    return String(cString: kind)
}
