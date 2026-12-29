import Foundation
import SQLCipher
import PersistenceKit

extension SQLiteConnection {
    static func setBusyTimeout(_ seconds: TimeInterval, on handle: OpaquePointer) throws {
        let rc = sqlite3_busy_timeout(handle, busyTimeoutMilliseconds(seconds))
        guard rc == SQLITE_OK else { throw busyTimeoutFailure(String(cString: sqlite3_errstr(rc))) }
    }

    static func busyTimeoutFailure(_ sqliteError: String) -> StorageError {
        .backendError(underlying: "sqlite open: busy timeout: \(sqliteError)")
    }
}
