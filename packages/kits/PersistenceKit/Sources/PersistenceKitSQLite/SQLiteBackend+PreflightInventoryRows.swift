// SQLiteBackend+PreflightInventoryRows.swift
//
// The inventory snapshot's size preflight before rows are read.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    /// Reject exact known canonical totals before `SELECT *`. SQLite stores
    /// JSON as arbitrary BLOB, so strict UTF-8 validity cannot be decided in
    /// SQL: that case contributes its raw byte count here, bounding its later
    /// FFI acquisition, then the decoded row is exact-counted before retain.
    func preflightInventoryRows(
        table: String,
        schema: TableDeclaration,
        limits: InventorySnapshotLimits,
        serializedBytes: Int
    ) throws {
        let columns = schema.columns + schema.generatedColumns.map {
            ColumnDeclaration(name: $0.name, type: $0.type, nullable: true)
        }
        guard !columns.isEmpty else { return }
        let expressions = try columns.map { column -> String in
            try validateSQLIdentifier(column.name)
            let keyBytes = column.name.utf8.count + 1
            let quoted = SQLQuoting.identifier(column.name)
            let bytes = "length(CAST(\(quoted) AS BLOB))"
            let textEncoding = "(3.0 + length(CAST(\(bytes) AS TEXT)) + \(bytes))"
            let blobEncoding = "(3.0 + length(CAST(\(bytes) AS TEXT)) + 2.0 * \(bytes))"
            let integerEncoding = "(2.0 + length(CAST(\(quoted) AS TEXT)))"
            // Mirror `readColumn`'s runtime-type fallback. This makes a wrong
            // SQLite storage class contribute its raw body (or its exact
            // canonical encoding) before `SELECT *`, rather than allowing an
            // arbitrarily large corrupt scalar to reach the FFI read.
            let runtimeEncoding = "CASE typeof(\(quoted)) WHEN 'integer' THEN \(integerEncoding) WHEN 'real' THEN 18.0 WHEN 'text' THEN \(textEncoding) WHEN 'blob' THEN \(blobEncoding) ELSE 1.0 END"
            let boundedContribution: String
            switch column.type {
            case .text:
                let plaintext = "(\(bytes) - 28)"
                let plaintextEncoding = "(3.0 + length(CAST(\(plaintext) AS TEXT)) + \(plaintext))"
                if encryptionConfig.usesRowCrypto,
                   rowCryptoProtectedColumns(for: table).contains(column.name),
                   columns.contains(where: { $0.name == rowCryptoKeyIDColumn }),
                   let keyID = encryptionConfig.keyIdentifier {
                    boundedContribution = "CASE WHEN typeof(\(quoted)) = 'blob' AND \(SQLQuoting.identifier(rowCryptoKeyIDColumn)) = \(SQLQuoting.stringLiteral(keyID)) AND \(bytes) >= 28 THEN \(plaintextEncoding) ELSE \(runtimeEncoding) END"
                } else {
                    boundedContribution = runtimeEncoding
                }
            case .blob:
                boundedContribution = runtimeEncoding
            case .json:
                // A valid JSON UTF-8 body is at least this large; invalid
                // UTF-8 expands to hex and is caught by exact post-read count.
                boundedContribution = "CASE WHEN typeof(\(quoted)) = 'blob' THEN \(bytes) ELSE \(runtimeEncoding) END"
            case .uuid:
                boundedContribution = "CASE WHEN typeof(\(quoted)) = 'text' AND \(bytes) = 36 THEN 38.0 ELSE \(runtimeEncoding) END"
            case .float:
                boundedContribution = runtimeEncoding
            case .bool:
                boundedContribution = "CASE WHEN typeof(\(quoted)) = 'integer' THEN 3.0 ELSE \(runtimeEncoding) END"
            case .int, .bitmap:
                boundedContribution = runtimeEncoding
            case .hlc:
                // HLC stores UInt64 bits in SQLite's signed Int64 slot. For a
                // negative stored integer, the unsigned canonical decimal has
                // 19 digits through 9_999_999_999_999_999_999 and 20 above.
                // Counting the stored minus sign would overcount the high-bit
                // boundary by one and reject an exact canonical fit.
                let unsignedDigits = "CASE WHEN \(quoted) < -8446744073709551616 THEN 19.0 WHEN \(quoted) < 0 THEN 20.0 ELSE length(CAST(\(quoted) AS TEXT)) END"
                boundedContribution = "CASE WHEN typeof(\(quoted)) = 'integer' THEN 2.0 + \(unsignedDigits) ELSE \(runtimeEncoding) END"
            case .timestamp:
                // Accepted RFC-3339 text is 20 or 24 bytes while canonical
                // epoch-millisecond encoding can be as short as `s:0`.
                // Subtracting at most 21 bytes preserves every exact canonical fit, yet any
                // corrupt text admitted to the row read is bounded by the
                // remaining budget plus that fixed parser-width allowance.
                boundedContribution = "CASE WHEN typeof(\(quoted)) = 'text' THEN MAX(\(bytes) - 21, 0) ELSE \(runtimeEncoding) END"
            case .fingerprint:
                boundedContribution = "CASE WHEN typeof(\(quoted)) = 'blob' AND \(bytes) = 32 THEN 66.0 ELSE \(runtimeEncoding) END"
            }
            return "CASE WHEN \(quoted) IS NULL THEN \(Double(keyBytes + 1)) ELSE \(Double(keyBytes)) + \(boundedContribution) END"
        }
        let separators = max(columns.count - 1, 0)
        let rowBoundedBytes = "(\(expressions.joined(separator: " + ")) + \(Double(separators)))"
        let remainingBytes = limits.maxSerializedBytes - serializedBytes
        let statement = try connection.prepareCached(
            "SELECT COUNT(*), CASE WHEN COALESCE(SUM(\(rowBoundedBytes)), 0.0) > \(Double(remainingBytes)) THEN 1 ELSE 0 END FROM \(SQLQuoting.identifier(table))"
        )
        defer { statement.finalize() }
        guard try statement.step() else { return }
        let count = statement.columnInt64(0)
        guard count <= Int64(limits.maxRowsPerTable) else {
            throw InventorySnapshotError.rowLimitExceeded(table: table, limit: limits.maxRowsPerTable)
        }
        guard statement.columnInt64(1) == 0 else {
            throw InventorySnapshotError.byteLimitExceeded(limit: limits.maxSerializedBytes)
        }
    }
}
