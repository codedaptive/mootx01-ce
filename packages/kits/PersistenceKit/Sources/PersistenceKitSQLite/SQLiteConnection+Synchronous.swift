import PersistenceKit

extension SQLiteConnection {
    func applySynchronous() throws {
        let want: Int64 = synchronous == .full ? 2 : 1
        try exec("PRAGMA synchronous = \(want);")
        try Self.checkSynchronous(synchronous, readBack: readPragmaInt64("synchronous"))
        #if canImport(Darwin)
        if synchronous == .full {
            try exec("PRAGMA fullfsync = ON;")
            try Self.requireReadBack("fullfsync", got: readPragmaInt64("fullfsync"), want: 1)
        }
        #endif
    }

    static func checkSynchronous(_ level: SQLiteSynchronous, readBack got: Int64) throws {
        try requireReadBack("synchronous", got: got, want: level == .full ? 2 : 1)
    }

    private static func requireReadBack(_ pragma: String, got: Int64, want: Int64) throws {
        guard got == want else {
            throw StorageError.backendError(underlying: "sqlite open: \(pragma) is \(got), not \(want)")
        }
    }

    private func readPragmaInt64(_ pragma: String) throws -> Int64 {
        let statement = try prepare("PRAGMA \(pragma)")
        defer { statement.finalize() }
        return try statement.step() ? statement.columnInt64(0) : 0
    }
}
