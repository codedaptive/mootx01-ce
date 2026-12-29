import SQLCipher

extension EstateEncryptionMigrator {
    /// The tables the ROWID PASS may rewrite, in BINARY name order: ordinary
    /// tables (`type` is `table`) that are not WITHOUT ROWID (`wr` is 0), and
    /// whose name does not begin `sqlite_`. Views, virtual tables and shadow
    /// tables have no rowid of their own to keep. The `sqlite_` tables belong to
    /// the engine (`sqlite_sequence`, the statistics tables) and are not rewritten.
    /// `pragma_table_list` takes its schema as a hidden argument.
    /// Internal, not private: its one caller is in EstateEncryptionMigrator+RowidPass.swift.
    static func rowidPassTables(_ db: OpaquePointer) throws -> [String] {
        var names: [String] = []
        try forEachRow(
            db,
            "SELECT name FROM pragma_table_list WHERE schema = 'main' AND type = 'table' AND wr = 0 ORDER BY name COLLATE BINARY;",
            [],
            step: "rowid"
        ) { stmt in
            let name = try strictColumnText(stmt, 0, step: "rowid")
            if !asciiFolded(name).starts(with: Array("sqlite_".utf8)) {
                names.append(name)
            }
        }
        return names
    }

    /// The rowid alias and the visible columns the ROWID PASS writes for one
    /// table, or nil when the table is left as `sqlcipher_export` copied it.
    ///
    /// A table with an index keeps its rowids through the copy already, so it is
    /// skipped. The index check counts `pragma_index_list`, which lists autoindexes
    /// too, so a UNIQUE or non-integer PRIMARY KEY also excludes the table. A
    /// column that is an INTEGER PRIMARY KEY is the rowid itself and survives the
    /// copy, so such a table is skipped too.
    ///
    /// The alias is the first of `rowid`, `_rowid_`, `oid` that no column is named.
    /// Every column counts, hidden ones included, because a hidden column shadows
    /// the alias the same way a visible one does. When all three are taken the
    /// result is nil: that is the documented residual for a table that names every
    /// alias.
    ///
    /// The columns are the visible ones (`hidden` is 0), in column order. A
    /// generated column (`hidden` 2 or 3) is computed by the engine on insert, so
    /// it is not written.
    /// Internal, not private: its one caller is in EstateEncryptionMigrator+RowidPass.swift.
    static func rowidPassPlan(
        _ db: OpaquePointer, table: String
    ) throws -> (alias: String, columns: [String])? {
        var indexCount: Int64 = 0
        try forEachRow(
            db, "SELECT COUNT(*) FROM pragma_index_list(?, 'main');", [table], step: "rowid"
        ) { stmt in indexCount = sqlite3_column_int64(stmt, 0) }
        guard indexCount == 0 else { return nil }

        var primaryKeyCount: Int64 = 0
        try forEachRow(
            db,
            "SELECT COUNT(*) FROM pragma_table_info(?, 'main') WHERE pk > 0;",
            [table],
            step: "rowid"
        ) { stmt in primaryKeyCount = sqlite3_column_int64(stmt, 0) }
        guard primaryKeyCount == 0 else { return nil }

        var columns: [(name: String, hidden: Int64)] = []
        try forEachRow(
            db,
            "SELECT name, hidden FROM pragma_table_xinfo(?, 'main') ORDER BY cid;",
            [table],
            step: "rowid"
        ) { stmt in
            let name = try strictColumnText(stmt, 0, step: "rowid")
            columns.append((name: name, hidden: sqlite3_column_int64(stmt, 1)))
        }
        let taken = columns.map { asciiFolded($0.name) }
        guard let alias = ["rowid", "_rowid_", "oid"].first(where: { candidate in
            !taken.contains(asciiFolded(candidate))
        }) else { return nil }
        return (alias: alias, columns: columns.filter { $0.hidden == 0 }.map { $0.name })
    }

    /// The UTF-8 bytes of `text` with ASCII `A` to `Z` lowered and every other
    /// byte unchanged. SQLite resolves identifiers with ASCII-only case folding,
    /// so the alias test folds the same way: a column named `ROWID` shadows the
    /// `rowid` alias. Swift's `lowercased()` is Unicode-aware and would also lower
    /// letters SQLite does not fold, so it is not used for this comparison.
    private static func asciiFolded(_ text: String) -> [UInt8] {
        text.utf8.map { byte in
            byte >= 0x41 && byte <= 0x5A ? byte | 0x20 : byte
        }
    }
}
