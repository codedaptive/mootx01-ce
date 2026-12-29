import Foundation
import SQLCipher
import PersistenceKit

extension SQLiteBackend {

    // MARK: - Dataset helpers

    func catalogColumnTypes(_ tableName: String) throws -> [String: ColumnType]? {
        let stmt: SQLiteStatement
        do {
            stmt = try connection.prepare("PRAGMA table_info(\(SQLQuoting.identifier(tableName)))")
        } catch StorageError.backendError(let underlying) {
            throw StorageError.backendError(underlying: "PRAGMA table_info: \(underlying)")
        }
        defer { stmt.finalize() }
        var types: [String: ColumnType] = [:]
        do {
            while try stmt.step() {
                if let name = stmt.columnText(1) { types[name] = Self.columnType(declaredType: stmt.columnText(2) ?? "") }
            }
        } catch StorageError.backendError(let underlying) {
            throw StorageError.backendError(underlying: "PRAGMA table_info query: \(underlying)")
        }
        return types.isEmpty ? nil : types
    }

    private static func columnType(declaredType: String) -> ColumnType {
        let declared = declaredType.uppercased()
        if declared.contains("INT") { return .int }
        if ["CHAR", "CLOB", "TEXT"].contains(where: declared.contains) { return .text }
        if declared.isEmpty || declared.contains("BLOB") { return .blob }
        return .float
    }

    /// Recover the primary-key column name for a dataset table via PRAGMA
    /// table_info. Returns nil when the table has no explicit PK (rowid
    /// synthetic key).
    ///
    /// PRAGMA table_info columns: cid(0), name(1), type(2), notnull(3),
    /// dflt_value(4), pk(5). The `pk` field is 0 for non-PK columns and
    /// >= 1 for PK columns (the index within a composite PK). Since dataset
    /// PKs are always single-column (spec §1 Non-goals), we return the first
    /// column with pk > 0.
    func pkColumnForDatasetTable(_ tableName: String) throws -> String? {
        let stmt = try connection.prepare("PRAGMA table_info(\(SQLQuoting.identifier(tableName)))")
        defer { stmt.finalize() }
        while try stmt.step() {
            let pkIndex = stmt.columnInt64(5)
            if pkIndex > 0 {
                return stmt.columnText(1)
            }
        }
        return nil
    }

    /// Read one aggregate result value from a statement column without a
    /// schema type hint.
    ///
    /// Uses SQLite's reported column affinity (SQLITE_INTEGER, SQLITE_FLOAT,
    /// SQLITE_TEXT, SQLITE_BLOB, SQLITE_NULL) to determine the TypedValue case.
    /// REAL columns return `.float(Double)` — f64, never f32 — applies the
    /// wire rule for columnStats min/max.
    func readAggregateValue(stmt: SQLiteStatement, index: Int32) -> TypedValue {
        let sqliteType = stmt.columnType(index)
        switch sqliteType {
        case SQLITE_NULL:    return .null
        case SQLITE_INTEGER: return .int(stmt.columnInt64(index))
        case SQLITE_FLOAT:   return .float(stmt.columnDouble(index))
        case SQLITE_TEXT:    return .text(stmt.columnText(index) ?? "")
        case SQLITE_BLOB:    return .blob(stmt.columnBlob(index) ?? Data())
        default:             return .null
        }
    }
}
