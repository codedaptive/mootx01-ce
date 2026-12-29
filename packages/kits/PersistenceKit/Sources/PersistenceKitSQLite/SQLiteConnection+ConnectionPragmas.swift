import PersistenceKit
import SQLCipher

extension SQLiteConnection {
    func applyConnectionPragmas() throws {
        try applySynchronous()
        try exec("PRAGMA wal_autocheckpoint = \(Self.walAutocheckpointPages);")
        try exec("PRAGMA journal_size_limit = \(Self.journalSizeLimitBytes);")
        try applyBusyTimeoutPragma()
        try exec("PRAGMA foreign_keys = ON;")
        try exec("PRAGMA mmap_size = 2147483648;")
        if let handle { _ = sqlite3_limit(handle, SQLITE_LIMIT_LENGTH, 0x7ffffffd) }
        try applyCacheAndTempStore()
    }

    private func applyBusyTimeoutPragma() throws {
        let sql = "PRAGMA busy_timeout = \(Self.busyTimeoutMilliseconds(busyTimeout));"
        do {
            try exec(sql)
        } catch let StorageError.backendError(underlying) {
            let execPrefix = "exec(\(sql)): "
            throw Self.busyTimeoutFailure(
                underlying.hasPrefix(execPrefix) ? String(underlying.dropFirst(execPrefix.count)) : underlying)
        }
    }
}
