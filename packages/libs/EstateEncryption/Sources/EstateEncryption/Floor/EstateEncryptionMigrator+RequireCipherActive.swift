import SQLCipher

extension EstateEncryptionMigrator {
    /// Accepts only the exact text "1". A keying that leaves no active codec,
    /// including SQLCipher's failed first initialisation, is refused before
    /// any write. Pure: nil models no row or NULL; nothing is read or changed.
    static func checkCipherStatus(_ status: String?, schema: String) throws {
        guard status == "1" else {
            throw MigrationError.cipherInactive(schema: schema)
        }
    }

    /// Requires an active codec on `schema` immediately after keying, before any
    /// write. A keying that leaves no codec, including SQLCipher's failed first
    /// initialisation, is refused with `cipherInactive` (ruling R-245). This reads only
    /// `PRAGMA <quoted schema>.cipher_status`; prepare or step failures report the
    /// SQLite message and primary/extended result codes, never key text or SQL.
    public static func requireCipherActive(_ db: OpaquePointer, schema: String) throws {
        if let override = cipherStatusOverride {
            try checkCipherStatus(override.status, schema: schema)
            return
        }
        var statement: OpaquePointer?
        defer { sqlite3_finalize(statement) }
        let sql = "PRAGMA \(sqlIdentifierQuoted(schema)).cipher_status;"
        guard sqlite3_prepare_v2(db, sql, -1, &statement, nil) == SQLITE_OK else {
            let extended = sqlite3_extended_errcode(db)
            let detail = "\(String(cString: sqlite3_errmsg(db))); rc=\(extended & 0xff) extended=\(extended)"
            throw sqliteError(step: "cipher status", detail: detail)
        }
        let rc = sqlite3_step(statement)
        guard rc == SQLITE_ROW || rc == SQLITE_DONE else {
            let extended = sqlite3_extended_errcode(db)
            let detail = "\(String(cString: sqlite3_errmsg(db))); rc=\(extended & 0xff) extended=\(extended)"
            throw sqliteError(step: "cipher status", detail: detail)
        }
        let status = rc == SQLITE_ROW
            ? sqlite3_column_text(statement, 0).map { String(cString: $0) }
            : nil
        try checkCipherStatus(status, schema: schema)
    }
}
