// SQLiteStorage+ClassifyUnderSharedLock.swift
//
// The admission's classification under a shared lock.

extension SQLiteStorage {

    /// The admission's classification, from the admission's own connection inside
    /// one read transaction, so every answer comes from the same shared lock: the
    /// catalog read takes the lock (a WAL read lock on a WAL file) and decodes page
    /// 1, through the key when `keyed`; `page_count` 0 is an empty file; and
    /// `journal_mode` reports `wal` exactly when header bytes 18-19 select WAL
    /// (SQLite opens such a file in WAL mode on its first read). A successful
    /// unkeyed read means the plaintext magic was there (SQLite refuses a file
    /// without it), and a successful keyed read is a SQLCipher file.
    ///
    /// No header byte is read through a second descriptor: closing any other
    /// descriptor on the main file drops every POSIX lock this process holds on
    /// it, this read's shared lock included, and another process could then take
    /// the lock. `BEGIN` and `COMMIT` write nothing under `query_only`.
    static func classifyUnderSharedLock(_ connection: SQLiteConnection, keyed: Bool) throws -> SQLiteEstateFileState {
        try connection.exec("BEGIN;")
        let pages: Int64
        let journalMode: String
        do {
            _ = try integerResult(connection, "SELECT count(*) FROM sqlite_schema")
            pages = try integerResult(connection, "PRAGMA page_count")
            journalMode = try textResult(connection, "PRAGMA journal_mode")
            try connection.exec("COMMIT;")
        } catch {
            try? connection.exec("ROLLBACK;")
            throw error
        }
        if pages == 0 { return .empty }
        if keyed { return .ciphertext }
        return .plaintext(journal: journalMode.lowercased() == "wal" ? .wal : .rollback)
    }

    /// The first column of the first row `sql` returns, as an integer (0 when
    /// there is no row).
    private static func integerResult(_ connection: SQLiteConnection, _ sql: String) throws -> Int64 {
        let statement = try connection.prepare(sql)
        defer { statement.finalize() }
        return try statement.step() ? statement.columnInt64(0) : 0
    }

    /// The first column of the first row `sql` returns, as text ("" when there is
    /// no row).
    private static func textResult(_ connection: SQLiteConnection, _ sql: String) throws -> String {
        let statement = try connection.prepare(sql)
        defer { statement.finalize() }
        return try statement.step() ? (statement.columnText(0) ?? "") : ""
    }
}
