import SQLite3
import PersistenceKitSQLite

// ## Why direct SQLite here (and not PersistenceKit)
//
// PersistenceKit's public surface is a `RowStore` over schemas the kit
// itself declares and migrates. It cannot open a foreign, third-party SQLite
// file (ChromaDB's schema) read-only. Reading an external tool's file format is
// codec territory and belongs to the adapter, the same boundary that lets
// `ExchangeAdapter` parse a foreign JSON file. So `MemPalaceChromaAdapter` speaks the system
// SQLite C API directly, with `SQLITE_OPEN_READONLY` so the palace can never be
// mutated.

/// The C progress callback. SQLite hands back only the opaque context
/// pointer, so the budget rides through it unretained — the connection
/// that installs this handler outlives every query it runs, and clears
/// the handler before closing.
private func memPalaceProgressHandler(_ context: UnsafeMutableRawPointer?) -> Int32 {
    guard let context else { return 0 }
    let budget = Unmanaged<MemPalaceImportBudget>.fromOpaque(context).takeUnretainedValue()
    budget.progressTicks += 1
    // Non-zero aborts the running statement with SQLITE_INTERRUPT.
    if budget.progressTicks * Int(budget.limits.sqliteProgressGrain)
        > budget.limits.maxSQLiteVMSteps {
        budget.interruptedByStepLimit = true
        return 1
    }
    return 0
}

/// A minimal read-only SQLite connection for foreign (non-PersistenceKit)
/// files, opened with `SQLITE_OPEN_READONLY` — the palace is never
/// written, structurally. All values are read as text (the adapter's
/// queries CAST numerics in SQL; see the stringification note in
/// MemPalaceChromaAdapter+ChromaNotes.swift).
///
/// Internal to VaultKit: this is adapter plumbing, not a storage API —
/// estate persistence stays with PersistenceKit.
///
/// Every connection carries the import's `MemPalaceImportBudget` and
/// installs a SQLite progress handler from it, so a query against an
/// untrusted palace is abandoned rather than run to completion.
final class SQLiteReadOnly {

    var handle: OpaquePointer?

    /// The running totals every read on this connection is charged to.
    let budget: MemPalaceImportBudget

    /// Open `path` read-only through `SQLiteOpen`, bounded by `budget`.
    /// Rethrows the SQLCipher initialisation refusal
    /// `StorageError.sqliteInitializeFailed(rc:)` unchanged. A non-OK
    /// SQLite open result throws `VaultKitError.adapterError` with the
    /// SQLite diagnostic.
    ///
    /// `budget` defaults to a fresh one at the shipping limits so a
    /// connection is never accidentally unbounded; callers importing a
    /// whole palace pass a shared budget instead, making the row and byte
    /// ceilings totals for the import.
    init(path: String, budget: MemPalaceImportBudget = MemPalaceImportBudget()) throws {
        self.budget = budget
        var db: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(path, &db, SQLITE_OPEN_READONLY, nil)
        guard rc == SQLITE_OK, let db else {
            let message = db.map { String(cString: sqlite3_errmsg($0)) } ?? "open failed"
            if let db { sqlite3_close_v2(db) }
            throw VaultKitError.adapterError("cannot open \(path) read-only: \(message)")
        }
        handle = db
        // The budget is passed unretained: this connection holds a strong
        // reference for its whole life and clears the handler in `deinit`
        // before closing, so the pointer can never outlive the object.
        sqlite3_progress_handler(
            db,
            budget.limits.sqliteProgressGrain,
            memPalaceProgressHandler,
            Unmanaged.passUnretained(budget).toOpaque())
    }

    deinit {
        if let handle {
            // Clear before close so no callback can fire against a
            // context pointer whose owner is going away.
            sqlite3_progress_handler(handle, 0, nil, nil)
            sqlite3_close_v2(handle)
        }
    }

    /// Run one SELECT with optional text bindings, materializing every
    /// row; each column comes back as optional text (`NULL` → nil).
    ///
    /// Bounded by the connection's budget exactly as `forEachRow` is —
    /// this is a thin accumulator over it. Prefer `forEachRow` when the
    /// caller can consume rows as they arrive; use this when it genuinely
    /// needs the whole result at once. `context` names the query and is
    /// passed to `forEachRow`: a prepare failure reads
    /// `prepare <context>: <SQLite diagnostic>`.
    func query(_ sql: String, bindings: [String] = [], context: String) throws -> [[String?]] {
        var rows: [[String?]] = []
        try forEachRow(sql, bindings: bindings, context: context) { rows.append($0) }
        return rows
    }
}
