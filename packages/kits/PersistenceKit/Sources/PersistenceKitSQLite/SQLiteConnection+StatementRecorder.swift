#if DEBUG
import SQLCipher
import PersistenceKit

extension SQLiteConnection {
    package func recordStatements() throws -> SQLStatementRecorder {
        let recorder = SQLStatementRecorder()
        let rc = sqlite3_trace_v2(handle, UInt32(SQLITE_TRACE_STMT), { _, context, statement, _ in
            guard let context, let statement, let expanded = sqlite3_expanded_sql(OpaquePointer(statement)) else { return 0 }
            defer { sqlite3_free(expanded) }
            Unmanaged<SQLStatementRecorder>.fromOpaque(context).takeUnretainedValue().record(String(cString: expanded))
            return 0
        }, Unmanaged.passUnretained(recorder).toOpaque())
        guard rc == SQLITE_OK else { throw StorageError.backendError(underlying: "sqlite3_trace_v2: \(rc)") }
        statementRecorder = recorder
        return recorder
    }
}
#endif
