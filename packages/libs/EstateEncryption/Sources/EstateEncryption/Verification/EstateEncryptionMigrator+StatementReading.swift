import Foundation
import SQLCipher

extension EstateEncryptionMigrator {
    /// The text of column `index` in the current row, decoded strictly as
    /// UTF-8. The verification gate keys its comparison on names read from
    /// `sqlite_master`, which are data from the file under check. A repairing
    /// decoder such as `String(cString:)` maps every invalid sequence to
    /// U+FFFD, so two distinct table names (`a\xFF` and `a` + U+FFFD) would
    /// become one map key: the second count overwrites the first and the
    /// other table is never counted. Strict decoding throws instead. A NULL is
    /// refused for the same reason: skipping a row would shorten the list
    /// silently.
    static func strictColumnText(
        _ stmt: OpaquePointer, _ index: Int32, step: String
    ) throws -> String {
        guard let base = sqlite3_column_text(stmt, index) else {
            throw sqliteError(step: step, detail: "NULL where text was expected")
        }
        // Read the byte length after the text pointer: SQLite documents that
        // order, since `sqlite3_column_text` may convert the value first.
        let bytes = UnsafeBufferPointer(start: base, count: Int(sqlite3_column_bytes(stmt, index)))
        guard let text = String(validating: bytes, as: UTF8.self) else {
            throw sqliteError(step: step, detail: "text is not valid UTF-8")
        }
        return text
    }

    /// Require that a `sqlite3_step` loop ended at `SQLITE_DONE`. A loop that
    /// stops on any other code (SQLITE_CORRUPT, SQLITE_NOMEM) has read only
    /// part of the result; treating that as complete would shorten the table
    /// list or the integrity findings without saying so.
    static func requireDone(_ rc: Int32, _ db: OpaquePointer, step: String) throws {
        guard rc == SQLITE_DONE else {
            throw sqliteError(step: step, detail: String(cString: sqlite3_errmsg(db)))
        }
    }

    /// Prepares `sql`, binds each of `parameters` as text in order, and calls
    /// `body` once per row. The rows are read until SQLITE_DONE, so a step that
    /// stops on an error throws rather than returning a short list. Parameters
    /// are bound, not spliced, so a table name never becomes SQL text here.
    static func forEachRow(
        _ db: OpaquePointer,
        _ sql: String,
        _ parameters: [String],
        step: String,
        _ body: (OpaquePointer) throws -> Void
    ) throws {
        var stmt: OpaquePointer?
        guard sqlite3_prepare_v2(db, sql, -1, &stmt, nil) == SQLITE_OK, let stmt else {
            throw sqliteError(step: step, detail: String(cString: sqlite3_errmsg(db)))
        }
        defer { sqlite3_finalize(stmt) }
        // SQLITE_TRANSIENT (-1): SQLite copies the bytes before the bind returns.
        let transient = unsafeBitCast(-1, to: sqlite3_destructor_type.self)
        for (index, value) in parameters.enumerated() {
            guard sqlite3_bind_text(stmt, Int32(index + 1), value, -1, transient) == SQLITE_OK else {
                throw sqliteError(step: step, detail: String(cString: sqlite3_errmsg(db)))
            }
        }
        var rc = sqlite3_step(stmt)
        while rc == SQLITE_ROW {
            try body(stmt)
            rc = sqlite3_step(stmt)
        }
        try requireDone(rc, db, step: step)
    }
}
