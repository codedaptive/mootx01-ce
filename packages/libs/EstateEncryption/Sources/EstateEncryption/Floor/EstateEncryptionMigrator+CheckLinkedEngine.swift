import SQLCipher

extension EstateEncryptionMigrator {
    /// Refuses a linked SQLite older than `floor`. Equal passes, so the floor itself is
    /// never refused. Pure: it reads nothing but its two arguments.
    static func checkSQLiteVersion(linked: Int32, floor: Int32) throws {
        guard linked >= floor else {
            throw MigrationError.sqliteVersionBelowFloor(linked: linked, floor: floor)
        }
    }

    /// Refuses a build with no cipher. Both `nil` (no row, or a NULL) and `""` count,
    /// because a build without SQLCipher answers `PRAGMA cipher_version` with no row, and
    /// a migration on that build would write the estate as plaintext. Pure: it reads
    /// nothing but its argument.
    static func checkCipherLinked(cipherVersion: String?) throws {
        guard let cipherVersion, !cipherVersion.isEmpty else {
            throw MigrationError.cipherNotLinked
        }
    }

    /// The entry-point check. `migrate`, `exportEncryptedCopy` and `verifyEncryptedCopy`
    /// each call it as their first statement, so an engine that fails either check
    /// refuses before any file is read, written, moved or removed, and before the daemon
    /// is queried. The version is checked first, so a build wrong in both reports the
    /// version.
    ///
    /// With `linkedEngineOverride` set, its values are checked. Otherwise the live values
    /// are checked: `sqlite3_libversion_number()`, then `PRAGMA cipher_version`.
    static func checkLinkedEngine() throws {
        if let engine = linkedEngineOverride {
            try checkSQLiteVersion(linked: engine.versionNumber, floor: sqliteVersionFloor)
            try checkCipherLinked(cipherVersion: engine.cipherVersion)
            return
        }
        try checkSQLiteVersion(linked: sqlite3_libversion_number(), floor: sqliteVersionFloor)
        try checkCipherLinked(cipherVersion: try liveCipherVersion())
    }

    /// `PRAGMA cipher_version` on a private `:memory:` connection, closed before this
    /// returns. The step result is decided by `cipherVersion(stepCode:columnText:errorMessage:)`:
    /// a statement that returns no row, or a NULL, gives nil. A failure to open, prepare or
    /// step throws `sqlite(step: "cipher check")` with SQLite's message: it is not reported as
    /// "no cipher", because that would name the wrong cause. The open goes through `sqliteOpenV2`,
    /// and a refusal there (`sqliteInitializeFailed`) propagates unchanged: it is not wrapped as
    /// `cipher check`, because the cause is the process, not the check. The connection is private,
    /// so the check never touches the estate or any file.
    private static func liveCipherVersion() throws -> String? {
        var handle: OpaquePointer?
        let openRc = try sqliteOpenV2(
            ":memory:", &handle, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        defer { sqlite3_close_v2(handle) }
        guard openRc == SQLITE_OK, let db = handle else {
            let detail = handle.map { String(cString: sqlite3_errmsg($0)) }
                ?? "open failed (rc \(openRc))"
            throw sqliteError(step: "cipher check", detail: detail)
        }
        var statement: OpaquePointer?
        defer { sqlite3_finalize(statement) }
        guard sqlite3_prepare_v2(db, "PRAGMA cipher_version;", -1, &statement, nil) == SQLITE_OK else {
            throw sqliteError(step: "cipher check", detail: String(cString: sqlite3_errmsg(db)))
        }
        let stepCode = sqlite3_step(statement)
        // The column is read only on `SQLITE_ROW`, because a failed step has no row to read. A
        // NULL column leaves `columnText` nil. `sqlite3_column_bytes` is read after
        // `sqlite3_column_text`, as SQLite requires.
        var columnText: String?
        if stepCode == SQLITE_ROW, let text = sqlite3_column_text(statement, 0) {
            let count = Int(sqlite3_column_bytes(statement, 0))
            columnText = String(decoding: UnsafeBufferPointer(start: text, count: count), as: UTF8.self)
        }
        return try cipherVersion(
            stepCode: stepCode, columnText: columnText,
            errorMessage: String(cString: sqlite3_errmsg(db)))
    }

    /// The decision `liveCipherVersion` makes from one `sqlite3_step` result on
    /// `PRAGMA cipher_version`, kept pure so each branch is testable without a live failure.
    /// `SQLITE_ROW` returns the column text, which `checkCipherLinked` then refuses if it is nil
    /// or empty. `SQLITE_DONE` returns nil, because a build with no cipher answers with no row.
    /// Any other code is a failure to run the statement, such as `SQLITE_ERROR` or `SQLITE_BUSY`.
    /// That throws `sqlite(step: "cipher check")` with SQLite's message and never returns nil,
    /// because nil reads as "no cipher" and would name the wrong cause.
    static func cipherVersion(
        stepCode: Int32, columnText: String?, errorMessage: String
    ) throws -> String? {
        switch stepCode {
        case SQLITE_ROW:
            return columnText
        case SQLITE_DONE:
            return nil
        default:
            throw sqliteError(step: "cipher check", detail: errorMessage)
        }
    }

    /// The dotted form of a `SQLITE_VERSION_NUMBER`, with integer division: 3039004 reads
    /// `3.39.4` and 3053001 reads `3.53.1`. Only the version refusal text uses it.
    static func dottedVersion(_ number: Int32) -> String {
        "\(number / 1_000_000).\((number / 1_000) % 1_000).\(number % 1_000)"
    }
}
