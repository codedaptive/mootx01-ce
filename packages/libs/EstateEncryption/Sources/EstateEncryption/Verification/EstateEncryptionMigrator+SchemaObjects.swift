import SQLCipher

extension EstateEncryptionMigrator {
    /// Every non-table schema object (index, trigger, view) by name.
    ///
    /// Row counts cannot see these. An index dropped by a conversion preserves
    /// every row, passes an integrity check, and passes a table-by-table count
    /// comparison — and changes retrieval, because the planner no longer has
    /// the index. `sqlcipher_export()` copies indexes and triggers, so this
    /// comparison is expected to hold; it is here because the failure it
    /// catches is silent in every other check.
    public static func schemaObjects(atPath path: String, keyHex: String? = nil) throws -> [String] {
        let db = try openRaw(path: path, keyHex: keyHex)
        defer { sqlite3_close_v2(db) }
        var stmt: OpaquePointer?
        guard sqlite3_prepare_v2(
            db,
            "SELECT type || ':' || name FROM sqlite_master "
            + "WHERE type IN ('index','trigger','view') AND name NOT LIKE 'sqlite_%' "
            + "ORDER BY type, name;",
            -1, &stmt, nil) == SQLITE_OK, let stmt else {
            throw sqliteError(
                step: "list schema objects", detail: String(cString: sqlite3_errmsg(db)))
        }
        defer { sqlite3_finalize(stmt) }
        var names: [String] = []
        var rc = sqlite3_step(stmt)
        while rc == SQLITE_ROW {
            names.append(try strictColumnText(stmt, 0, step: "list schema objects"))
            rc = sqlite3_step(stmt)
        }
        try requireDone(rc, db, step: "list schema objects")
        return names
    }
}
