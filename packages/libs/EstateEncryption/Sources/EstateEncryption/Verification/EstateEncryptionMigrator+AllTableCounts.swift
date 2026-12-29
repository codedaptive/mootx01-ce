import SQLCipher

extension EstateEncryptionMigrator {
    /// Every user table (name → TOTAL row count) of the database at `path`,
    /// enumerated from `sqlite_master`. Enumerated, not listed: a gate built
    /// on a fixed table list goes silently incomplete the day the schema
    /// grows a table (audit history, diary, erasure ledger…), and an
    /// unfaithful copy could then pass by preserving only the listed four.
    /// Keyed by `TableName`, which compares names by their bytes.
    public static func allTableCounts(atPath path: String, keyHex: String? = nil) throws -> [TableName: Int] {
        let db = try openRaw(path: path, keyHex: keyHex)
        defer { sqlite3_close_v2(db) }
        var stmt: OpaquePointer?
        guard sqlite3_prepare_v2(
            db,
            "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name;",
            -1, &stmt, nil) == SQLITE_OK, let stmt else {
            throw sqliteError(
                step: "list tables", detail: String(cString: sqlite3_errmsg(db)))
        }
        defer { sqlite3_finalize(stmt) }
        var names: [String] = []
        var rc = sqlite3_step(stmt)
        while rc == SQLITE_ROW {
            names.append(try strictColumnText(stmt, 0, step: "list tables"))
            rc = sqlite3_step(stmt)
        }
        try requireDone(rc, db, step: "list tables")
        var counts: [TableName: Int] = [:]
        for table in names {
            counts[TableName(table)] = try countRows(db, table: table)
        }
        return counts
    }
}
