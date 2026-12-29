import SQLCipher

/// A statement failed to prepare or step. The SQLite message is the detail.
private struct RowidQueryError: Error, CustomStringConvertible {
    let message: String
    var description: String { "query failed: \(message)" }
}

/// Every row of `sql` read on `db`, column by column, with each value typed.
public func rowidRows(_ db: OpaquePointer, _ sql: String) throws -> [[RowidCell]] {
    var statement: OpaquePointer?
    guard sqlite3_prepare_v2(db, sql, -1, &statement, nil) == SQLITE_OK, let statement else {
        throw RowidQueryError(message: String(cString: sqlite3_errmsg(db)))
    }
    defer { sqlite3_finalize(statement) }
    var rows: [[RowidCell]] = []
    while true {
        let step = sqlite3_step(statement)
        if step == SQLITE_DONE { return rows }
        guard step == SQLITE_ROW else {
            throw RowidQueryError(message: String(cString: sqlite3_errmsg(db)))
        }
        var row: [RowidCell] = []
        for column in 0..<sqlite3_column_count(statement) {
            switch sqlite3_column_type(statement, column) {
            case SQLITE_INTEGER:
                row.append(.int(sqlite3_column_int64(statement, column)))
            case SQLITE_FLOAT:
                row.append(.real(sqlite3_column_double(statement, column)))
            case SQLITE_TEXT:
                row.append(.text(String(cString: sqlite3_column_text(statement, column))))
            case SQLITE_BLOB:
                let count = Int(sqlite3_column_bytes(statement, column))
                let bytes = sqlite3_column_blob(statement, column)?.assumingMemoryBound(to: UInt8.self)
                row.append(.blob(bytes.map { Array(UnsafeBufferPointer(start: $0, count: count)) } ?? []))
            default:
                row.append(.null)
            }
        }
        rows.append(row)
    }
}
