// SQLiteStatement+Bind.swift
//
// Binding TypedValues to a statement, and stepping it.

import Foundation
import EstateEncryption
import MootProductIdentity
import OSLog
import SubstrateTypes
import SQLCipher
import PersistenceKit
import PersistenceKitSQLiteConfig

extension SQLiteStatement {
    // MARK: - Bind

    package func bind(_ value: TypedValue, at index: Int32) throws {
        guard let stmt else { throw StorageError.backendError(underlying: "stmt finalized") }
        switch value {
        case .null:
            sqlite3_bind_null(stmt, index)
        case .bool(let b):
            sqlite3_bind_int64(stmt, index, b ? 1 : 0)
        case .int(let i):
            sqlite3_bind_int64(stmt, index, sqlite3_int64(i))
        case .bitmap(let i):
            sqlite3_bind_int64(stmt, index, sqlite3_int64(i))
        case .float(let d):
            sqlite3_bind_double(stmt, index, d)
        case .text(let s):
            // The explicit UTF-8 byte count makes SQLite store the whole text,
            // a NUL and what follows it included, as the Rust port's binding
            // does; a count of -1 would end the value at the first NUL. The
            // 64-bit form takes the count without narrowing it.
            sqlite3_bind_text64(stmt, index, s, sqlite3_uint64(s.utf8.count), SQLITE_TRANSIENT, UInt8(SQLITE_UTF8))
        case .blob(let data):
            try data.withUnsafeBytes { buf in
                let rc = sqlite3_bind_blob(stmt, index, buf.baseAddress, Int32(buf.count), SQLITE_TRANSIENT)
                if rc != SQLITE_OK { throw StorageError.backendError(underlying: "bind blob") }
            }
        case .uuid(let u):
            sqlite3_bind_text(stmt, index, u.uuidString, -1, SQLITE_TRANSIENT)
        case .timestamp(let d):
            let iso = ISO8601.string(from: d)
            sqlite3_bind_text(stmt, index, iso, -1, SQLITE_TRANSIENT)
        case .json(let data):
            try data.withUnsafeBytes { buf in
                let rc = sqlite3_bind_blob(stmt, index, buf.baseAddress, Int32(buf.count), SQLITE_TRANSIENT)
                if rc != SQLITE_OK { throw StorageError.backendError(underlying: "bind json") }
            }
        case .hlc(let hlc):
            // Int64(bitPattern:) preserves the bit pattern when the
            // node byte sets the top bit (e.g. nodeID -1 → 0xFF <<
            // 56). The bare Int64() traps with "Not enough bits".
            // The read side already uses UInt64(bitPattern:)
            // (`SQLiteBackend.readColumn`) — this keeps write/read
            // symmetric.
            sqlite3_bind_int64(stmt, index, Int64(bitPattern: hlc.packed))
        case .fingerprint(let fp):
            try fp.wireBytes.withUnsafeBytes { buf in
                let rc = sqlite3_bind_blob(stmt, index, buf.baseAddress, Int32(buf.count), SQLITE_TRANSIENT)
                if rc != SQLITE_OK { throw StorageError.backendError(underlying: "bind fingerprint") }
            }
        case .array(let values):
            // Serialize as JSON array.
            let encoded = try JSONEncoder().encode(values.map { JSONTypedValue($0) })
            try encoded.withUnsafeBytes { buf in
                let rc = sqlite3_bind_blob(stmt, index, buf.baseAddress, Int32(buf.count), SQLITE_TRANSIENT)
                if rc != SQLITE_OK { throw StorageError.backendError(underlying: "bind array") }
            }
        }
    }

    package func step() throws -> Bool {
        guard let stmt else { throw StorageError.backendError(underlying: "stmt finalized") }
        let rc = sqlite3_step(stmt)
        if rc == SQLITE_ROW { return true }
        if rc == SQLITE_DONE { return false }
        let msg = connection?.lastErrorMessage ?? "step failed"
        throw StorageError.backendError(underlying: "step: \(msg)")
    }
}
