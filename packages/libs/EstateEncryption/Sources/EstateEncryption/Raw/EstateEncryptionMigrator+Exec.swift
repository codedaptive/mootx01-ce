import SQLCipher

extension EstateEncryptionMigrator {
    /// Run one statement, mapping failure to `MigrationError`. `step` is the
    /// human name reported on failure; the SQL itself is never reported.
    public static func exec(_ db: OpaquePointer, sql: String, step: String) throws {
        var errMsg: UnsafeMutablePointer<CChar>?
        if sqlite3_exec(db, sql, nil, nil, &errMsg) != SQLITE_OK {
            let detail = errMsg.map { String(cString: $0) } ?? "unknown sqlite error"
            if let errMsg { sqlite3_free(errMsg) }
            throw sqliteError(step: step, detail: detail)
        }
    }
}
