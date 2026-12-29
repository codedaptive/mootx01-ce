// SQLiteBackend+ReadColumn.swift
//
// The backend's typed column reads.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    /// Read one column from the current statement row into a TypedValue.
    ///
    /// **Type-tolerant vs. parse-failure distinction:**
    /// - Type-tolerant decode (valid value in the wrong column affinity) stays:
    ///   e.g. an INTEGER stored for a .uuid column is passed through as
    ///   `.text` so the caller sees the raw value rather than an opaque error.
    ///   This handles legitimate SQLite affinity coercions for VALID data.
    /// - Parse-failure on a VALID TEXT column becomes a thrown
    ///   `.corruptStoredValue` error: if the stored string cannot be parsed as
    ///   the declared type (UUID or ISO-8601 timestamp), the data is corrupt
    ///   and we must not silently substitute a random UUID or epoch-0 date.
    func readColumn(
        stmt: SQLiteStatement,
        index: Int32,
        schema: TableDeclaration?,
        columnName: String,
        table: String
    ) throws -> TypedValue {
        let sqliteType = stmt.columnType(index)
        if sqliteType == SQLITE_NULL { return .null }
        let kitType = declaredColumnType(schema: schema, columnName: columnName)

        switch sqliteType {
        case SQLITE_INTEGER:
            let i = stmt.columnInt64(index)
            switch kitType {
            case .bitmap: return .bitmap(i)
            case .bool: return .bool(i != 0)
            case .hlc: return .hlc(unpackHLC(UInt64(bitPattern: i)))
            default: return .int(i)
            }
        case SQLITE_FLOAT:
            return .float(stmt.columnDouble(index))
        case SQLITE_TEXT:
            let s = stmt.columnText(index) ?? ""
            switch kitType {
            case .uuid:
                // A stored UUID string that cannot be parsed is corrupt data —
                // substituting UUID() would create a silent data identity lie.
                // Throw so the caller knows the row is unreadable.
                guard let uuid = UUID(uuidString: s) else {
                    throw StorageError.corruptStoredValue(
                        table: table,
                        column: columnName,
                        storedText: s
                    )
                }
                return .uuid(uuid)
            case .timestamp:
                // A stored timestamp string that cannot be parsed is corrupt data —
                // substituting epoch-0 would silently mis-date every downstream
                // consumer. Throw so the caller knows the row is unreadable.
                guard let date = ISO8601.date(from: s) else {
                    throw StorageError.corruptStoredValue(
                        table: table,
                        column: columnName,
                        storedText: s
                    )
                }
                return .timestamp(date)
            default: return .text(s)
            }
        case SQLITE_BLOB:
            let d = stmt.columnBlob(index) ?? Data()
            switch kitType {
            case .fingerprint where d.count == 32: return .fingerprint(try Fingerprint256(wireBytes: [UInt8](d)))
            case .json: return .json(d)
            default: return .blob(d)
            }
        default:
            return .null
        }
    }

    private func unpackHLC(_ packed: UInt64) -> HLC {
        // Canonical inverse of HLC.packed. Layout: node<<56 | logical<<40 | physical.
        // HLC.packed stores the three fields in that order; HLC(packed:) recovers
        // them exactly, giving bit-identical round-trips through SQLite INTEGER.
        return HLC(packed: packed)
    }
}
