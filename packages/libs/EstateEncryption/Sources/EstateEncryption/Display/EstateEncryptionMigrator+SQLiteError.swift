extension EstateEncryptionMigrator {
    /// The constructor for a `sqlite` error over raw text. Both `step` and
    /// `detail` are escaped here, once. Either may carry text read from the
    /// estate: a table name inside a count step, or a SQLite message that
    /// quotes a name. The stored text is escaped, so `description` renders it
    /// as it is. A detail that is already display-safe goes through
    /// `sqliteErrorEscapedDetail` instead, since this constructor would escape
    /// it a second time.
    static func sqliteError(step: String, detail: String) -> MigrationError {
        .sqlite(step: escapedForDisplay(step), detail: escapedForDisplay(detail))
    }

    /// The constructor for a `sqlite` error whose detail is already display-safe
    /// (R-67): the integrity findings, which `integrityFindingsDescription` has
    /// quoted and escaped entry by entry, and the rewritten-rows mismatch of the
    /// ROWID PASS, which `quotedForDisplay` has quoted for its table name. Only
    /// `step` is escaped here, so the detail is escaped exactly once and stored
    /// as given. Raw SQLite text goes through `sqliteError`, never this function.
    static func sqliteErrorEscapedDetail(
        step: String, escapedDetail: String
    ) -> MigrationError {
        .sqlite(step: escapedForDisplay(step), detail: escapedDetail)
    }
}
