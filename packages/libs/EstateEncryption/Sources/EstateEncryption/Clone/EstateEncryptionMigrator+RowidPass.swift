import SQLCipher

extension EstateEncryptionMigrator {
    /// The ROWID PASS. `sqlcipher_export` copies rows with
    /// `INSERT INTO target.x SELECT * FROM main.x`. For a table with no
    /// INTEGER PRIMARY KEY and no index, SQLite's transfer optimisation
    /// (xferOptimization) does not carry the source rowids into the target; it
    /// allocates new ones. A gap that a DELETE left in the source closes in the
    /// copy, so rowids 1, 3, 4 come out as 1, 2, 3. This pass rewrites each such
    /// table in the copy with its source rowids, so the copy keeps them.
    ///
    /// Runs on the connection that ran `sqlcipher_export`, with the copy attached
    /// as `encrypted`. Tables are visited in BINARY name order, and each is
    /// rewritten in one ordered statement with explicit rowids, so the result
    /// does not depend on the order SQLite scans the source. Any failure throws,
    /// and the caller's cleanup removes the copy.
    ///
    /// `sqlcipher_export` also writes the source's triggers, views and virtual
    /// tables into the copy's schema, after the rows. This pass runs before DETACH,
    /// on the connection that ran the export, and that connection does not reload
    /// the copy's schema, so the DELETE and INSERT fire none of the copied
    /// triggers. A pass run after a DETACH and a re-ATTACH would fire them and
    /// write log rows into the copy (`v06_triggerLogRowsEqualTheSource` is the
    /// tripwire).
    ///
    /// The copy matches the source in every value SQL can observe, or the export
    /// fails. `sqlcipher_export` copies the stored records raw, under the
    /// IgnoreChecks flag, so a source whose rows break its own declared schema
    /// reaches the copy unchanged. The INSERT below re-applies column affinity,
    /// NOT NULL conflict clauses, CHECK and STRICT, so it could change such a row
    /// or drop it. Two rules prevent that:
    ///   - The connection runs with `PRAGMA ignore_check_constraints` ON, the
    ///     setting `sqlcipher_export` copies under, so CHECK does not reject a row
    ///     the source stores. The value read before the pass is restored on every
    ///     exit. A restore that fails after a successful pass fails the export at
    ///     step `rowid`. After a failure, the original error is the one thrown.
    ///     The restore is not observable from a test: `exportEncryptedCopy`
    ///     closes its connection when it returns, so no caller reads the value
    ///     after the restore.
    ///   - After each table's INSERT, `rowidPassVerify` compares the copy with the
    ///     source. A mismatch fails the export at step `rowid`, with the table's
    ///     display-quoted name. An error the INSERT raises itself, such as a NOT
    ///     NULL ABORT, also fails the export at step `rowid`, with SQLite's message.
    ///
    /// Performance: each eligible table is written twice, once by
    /// `sqlcipher_export` and once by this pass. The second write is accepted. It
    /// is the step that puts the source's rowids back, and it runs only for keyless,
    /// index-less tables.
    static func runRowidPass(_ db: OpaquePointer) throws {
        let previous = try ignoreChecksValue(db)
        do {
            try exec(db, sql: "PRAGMA ignore_check_constraints = ON;", step: "rowid")
            for table in try rowidPassTables(db) {
                guard let plan = try rowidPassPlan(db, table: table) else { continue }
                let target = "encrypted.\(sqlIdentifierQuoted(table))"
                let source = "main.\(sqlIdentifierQuoted(table))"
                let alias = sqlIdentifierQuoted(plan.alias)
                let list = ([alias] + plan.columns.map { sqlIdentifierQuoted($0) })
                    .joined(separator: ", ")
                try exec(db, sql: "DELETE FROM \(target);", step: "rowid")
                try exec(
                    db,
                    sql: "INSERT INTO \(target)(\(list)) SELECT \(list) FROM \(source) ORDER BY \(alias);",
                    step: "rowid")
                try rowidPassVerify(db, table: table, plan: plan)
            }
        } catch {
            // The original error is the one thrown. A restore that fails here is
            // dropped, because the caller reports the failure that came first.
            _ = try? exec(db, sql: "PRAGMA ignore_check_constraints = \(previous);", step: "rowid")
            throw error
        }
        try exec(db, sql: "PRAGMA ignore_check_constraints = \(previous);", step: "rowid")
    }

    /// The value of `PRAGMA ignore_check_constraints` before the pass changes it.
    /// The pragma always returns one row, so a missing row is a failure of the
    /// read, reported at step `rowid` before anything is changed.
    private static func ignoreChecksValue(_ db: OpaquePointer) throws -> Int64 {
        var value: Int64?
        try forEachRow(db, "PRAGMA ignore_check_constraints;", [], step: "rowid") { stmt in
            value = sqlite3_column_int64(stmt, 0)
        }
        guard let value else {
            throw sqliteError(step: "rowid", detail: "ignore_check_constraints returned no row")
        }
        return value
    }

    /// The check after one table's rewrite (A2). The copy must hold as many rows
    /// as the source, and every source row must have a copy row with the same
    /// rowid alias whose `quote()` of each visible column is the same text.
    /// `quote()` keeps the storage class, so `'007'` and `7` differ, where a
    /// plain comparison under column affinity can call them equal. The query runs
    /// on the copy before DETACH, on the
    /// connection that wrote it. A table with no visible columns compares the
    /// alias alone.
    ///
    /// A mismatch throws at step `rowid`. The detail is the display-quoted table
    /// name, written through `sqliteErrorEscapedDetail` so the name is escaped
    /// once.
    private static func rowidPassVerify(
        _ db: OpaquePointer, table: String, plan: (alias: String, columns: [String])
    ) throws {
        let source = "main.\(sqlIdentifierQuoted(table))"
        let target = "encrypted.\(sqlIdentifierQuoted(table))"
        let alias = sqlIdentifierQuoted(plan.alias)
        let columnMatches: [String] = plan.columns.map { column -> String in
            let name = sqlIdentifierQuoted(column)
            return "quote(e.\(name)) IS quote(m.\(name))"
        }
        let match = (["e.\(alias) = m.\(alias)"] + columnMatches).joined(separator: " AND ")
        let sql = "SELECT (SELECT count(*) FROM \(source)) = (SELECT count(*) FROM \(target))"
            + " AND NOT EXISTS (SELECT 1 FROM \(source) AS m WHERE NOT EXISTS"
            + " (SELECT 1 FROM \(target) AS e WHERE \(match)));"
        // Zero unless the query returned 1. A query that returns no row also
        // leaves zero, so the check fails closed.
        var holds: Int64 = 0
        try forEachRow(db, sql, [], step: "rowid") { stmt in
            holds = sqlite3_column_int64(stmt, 0)
        }
        guard holds == 1 else {
            throw sqliteErrorEscapedDetail(
                step: "rowid",
                escapedDetail: "the rewritten rows of \(quotedForDisplay(table)) differ from the source")
        }
    }
}
