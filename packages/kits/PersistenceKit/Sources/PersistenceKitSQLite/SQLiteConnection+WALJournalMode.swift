import Foundation
import SQLCipher
import PersistenceKit

extension SQLiteConnection {
    func applyWALJournalMode() throws {
        guard let handle else { throw StorageError.backendError(underlying: "connection closed") }
        let stmt = try prepare("PRAGMA journal_mode = WAL;")
        defer { stmt.finalize() }
        let reported = try stmt.step() ? stmt.columnText(0) ?? "" : ""
        let hasFile = sqlite3_db_filename(handle, "main").map { $0.pointee != 0 } ?? false
        try Self.requireWALJournalMode(reported: reported, hasFile: hasFile)
    }

    static func requireWALJournalMode(reported: String, hasFile: Bool) throws {
        if reported == "wal" || (reported == "memory" && !hasFile) { return }
        throw StorageError.backendError(underlying: "sqlite open: journal_mode is \(reported), not wal")
    }
}
