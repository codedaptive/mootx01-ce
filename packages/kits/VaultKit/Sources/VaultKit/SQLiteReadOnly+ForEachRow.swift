import SQLite3

// SQLiteReadOnly.forEachRow — the streaming, budget-charged row reader every query goes through.

extension SQLiteReadOnly {

    /// Run one SELECT and hand each row to `body` as it is stepped, never
    /// holding more than the current row.
    ///
    /// `context` names the query for its prepare error: a statement that
    /// fails to prepare throws `prepare <context>: <SQLite diagnostic>`,
    /// the same text the Rust port gives for the same query.
    ///
    /// Every row is charged to the budget — one row against
    /// `maxImportRows`, its column bytes against `maxMaterializedBytes` —
    /// so a scan over an untrusted palace stops at the ceiling instead of
    /// consuming memory without limit. A query the progress handler
    /// interrupts is reported as the step limit by name rather than as
    /// SQLite's generic "interrupted" diagnostic.
    func forEachRow(
        _ sql: String, bindings: [String] = [], context: String,
        _ body: ([String?]) throws -> Void
    ) throws {
        var stmt: OpaquePointer?
        guard sqlite3_prepare_v2(handle, sql, -1, &stmt, nil) == SQLITE_OK, let stmt else {
            // The progress handler runs during prepare as well as step —
            // SQLite may interrupt while it is still planning the query, and
            // a degenerate plan is exactly the case the step budget exists
            // to catch. Name the limit here too, or the guard reports itself
            // as a bare "interrupted".
            if budget.interruptedByStepLimit { throw budget.stepLimitError() }
            throw VaultKitError.adapterError(
                "prepare \(context): \(String(cString: sqlite3_errmsg(handle)))")
        }
        defer { sqlite3_finalize(stmt) }

        // SQLITE_TRANSIENT: SQLite copies the bound text immediately, so the
        // Swift string's lifetime ends safely at the call boundary.
        let transient = unsafeBitCast(-1, to: sqlite3_destructor_type.self)
        for (index, value) in bindings.enumerated() {
            guard sqlite3_bind_text(stmt, Int32(index + 1), value, -1, transient) == SQLITE_OK
            else {
                if budget.interruptedByStepLimit { throw budget.stepLimitError() }
                throw VaultKitError.adapterError(
                    "bind failed: \(String(cString: sqlite3_errmsg(handle)))")
            }
        }

        while true {
            let rc = sqlite3_step(stmt)
            if rc == SQLITE_DONE { break }
            guard rc == SQLITE_ROW else {
                // The progress handler aborts a runaway statement with
                // SQLITE_INTERRUPT; name the limit that did it rather
                // than leaving the caller with "interrupted".
                if budget.interruptedByStepLimit { throw budget.stepLimitError() }
                throw VaultKitError.adapterError(
                    "step failed: \(String(cString: sqlite3_errmsg(handle)))")
            }
            let columnCount = sqlite3_column_count(stmt)
            var row: [String?] = []
            row.reserveCapacity(Int(columnCount))
            var rowBytes = 0
            for column in 0..<columnCount {
                if let text = sqlite3_column_text(stmt, column) {
                    // sqlite3_column_bytes is the byte length of the value
                    // just read as text — the honest memory cost of this
                    // column, and cheaper than measuring the Swift String.
                    rowBytes += Int(sqlite3_column_bytes(stmt, column))
                    row.append(String(cString: text))
                } else {
                    row.append(nil)
                }
            }
            try budget.chargeRow(byteCount: rowBytes)
            try body(row)
        }
    }
}
