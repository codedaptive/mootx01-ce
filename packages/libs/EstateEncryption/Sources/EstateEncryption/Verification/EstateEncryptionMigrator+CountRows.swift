import SQLCipher

extension EstateEncryptionMigrator {
    /// `SELECT COUNT(*)` on one table. A missing table (or a wrong key,
    /// which makes page 1 undecodable) surfaces as a thrown error, never
    /// as zero — a fabricated zero could make a truncated copy "match" an
    /// empty table.
    public static func countRows(_ db: OpaquePointer, table: String) throws -> Int {
        var stmt: OpaquePointer?
        let sql = "SELECT COUNT(*) FROM \(sqlIdentifierQuoted(table));"
        guard sqlite3_prepare_v2(db, sql, -1, &stmt, nil) == SQLITE_OK,
              let stmt else {
            throw sqliteError(
                step: "count \(table)", detail: String(cString: sqlite3_errmsg(db)))
        }
        defer { sqlite3_finalize(stmt) }
        guard sqlite3_step(stmt) == SQLITE_ROW else {
            throw sqliteError(
                step: "count \(table)", detail: String(cString: sqlite3_errmsg(db)))
        }
        return Int(sqlite3_column_int64(stmt, 0))
    }
}
