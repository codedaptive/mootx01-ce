import SQLCipher

extension EstateEncryptionMigrator {
    /// The findings of a failed `PRAGMA integrity_check` as display text (R-67).
    /// An empty result reads `no result rows`. Otherwise each finding is quoted
    /// by `quotedForDisplay`, so its raw text is escaped exactly once, and the
    /// entries are joined by `; `. A finding names a table or index from the
    /// file being checked, so it is never written bare.
    static func integrityFindingsDescription(_ findings: [String]) -> String {
        if findings.isEmpty { return "no result rows" }
        return findings.map { quotedForDisplay($0) }.joined(separator: "; ")
    }

    /// `PRAGMA integrity_check` on the database at `path`. Throws unless the
    /// result is exactly the single row "ok". Structural soundness is a
    /// precondition the row-count gate cannot see: counts read intact B-tree
    /// paths and say nothing about corruption elsewhere in a page. The findings
    /// in the error are display text from `integrityFindingsDescription` (R-67),
    /// escaped once.
    public static func assertIntegrity(atPath path: String, keyHex: String? = nil) throws {
        let db = try openRaw(path: path, keyHex: keyHex)
        defer { sqlite3_close_v2(db) }
        var stmt: OpaquePointer?
        guard sqlite3_prepare_v2(db, "PRAGMA integrity_check;", -1, &stmt, nil) == SQLITE_OK,
              let stmt else {
            throw sqliteError(
                step: "integrity_check", detail: String(cString: sqlite3_errmsg(db)))
        }
        defer { sqlite3_finalize(stmt) }
        var findings: [String] = []
        var rc = sqlite3_step(stmt)
        while rc == SQLITE_ROW {
            findings.append(try strictColumnText(stmt, 0, step: "integrity_check"))
            rc = sqlite3_step(stmt)
        }
        try requireDone(rc, db, step: "integrity_check")
        guard findings == ["ok"] else {
            throw sqliteErrorEscapedDetail(
                step: "integrity_check", escapedDetail: integrityFindingsDescription(findings))
        }
    }
}
