// PostgreSQLBackend+InventoryPreflight.swift
//
// PostgreSQLBackend inventory snapshot row and byte preflight.

import Foundation
import SubstrateTypes
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLBackend {

    func preflightInventoryRows(
        table: String,
        columns: [ColumnDeclaration],
        limits: InventorySnapshotLimits,
        serializedBytes: Int,
        connection: PostgresConnection
    ) async throws {
        let countRows = try await connection.executeParameterized(
            "SELECT COUNT(*) AS \"inventory_count\" FROM \(SQLQuoting.identifier(table))",
            bindings: [], logger: logger
        )
        var count: Int64 = 0
        for try await countRow in countRows {
            count = try countRow.makeRandomAccess()["inventory_count"].decode(Int64.self, context: .default)
            break
        }
        guard count <= Int64(limits.maxRowsPerTable) else {
            throw InventorySnapshotError.rowLimitExceeded(table: table, limit: limits.maxRowsPerTable)
        }

        let expressions = columns.map { column -> String in
            let keyBytes = column.name.utf8.count + 1
            let quoted = "\"\(column.name)\""
            let exactValueBytes: String
            switch column.type {
            case .text:
                let bytes = "OCTET_LENGTH(\(quoted)::text)::numeric"
                exactValueBytes = "(3::numeric + LENGTH(\(bytes)::text)::numeric + \(bytes))"
            case .blob:
                let bytes = "OCTET_LENGTH(\(quoted))::numeric"
                exactValueBytes = "(3::numeric + LENGTH(\(bytes)::text)::numeric + 2::numeric * \(bytes))"
            case .json:
                // JSONB::text is PostgreSQL's valid UTF-8 decoded payload.
                let bytes = "OCTET_LENGTH(\(quoted)::text)::numeric"
                exactValueBytes = "(3::numeric + LENGTH(\(bytes)::text)::numeric + \(bytes))"
            case .uuid:
                exactValueBytes = "38::numeric"
            case .float:
                exactValueBytes = "18::numeric"
            case .bool:
                exactValueBytes = "3::numeric"
            case .int, .bitmap:
                exactValueBytes = "(2::numeric + LENGTH(\(quoted)::text)::numeric)"
            case .hlc:
                let unsigned = "CASE WHEN \(quoted) < 0 THEN 18446744073709551616::numeric + \(quoted)::numeric ELSE \(quoted)::numeric END"
                exactValueBytes = "(2::numeric + LENGTH((\(unsigned))::text)::numeric)"
            case .timestamp:
                // `infinity` and `-infinity` have no epoch milliseconds (the
                // bigint cast fails on the server), so they are sized as a
                // one-digit number; the strict decoder then refuses them
                // (I-3), so the estimate never stands for a captured value.
                let milliseconds = "CASE WHEN isfinite(\(quoted)) THEN ROUND(EXTRACT(EPOCH FROM \(quoted)) * 1000)::bigint ELSE 0::bigint END"
                exactValueBytes = "(2::numeric + LENGTH(\(milliseconds)::text)::numeric)"
            case .fingerprint:
                let bytes = "OCTET_LENGTH(\(quoted))::numeric"
                // Valid fingerprints are fixed 32-byte values and encode to
                // 66 canonical bytes. A malformed BYTEA remains subject to
                // strict decode, but its raw body must first be bounded so a
                // corrupt oversized value cannot reach the row materializer.
                exactValueBytes = "CASE WHEN \(bytes) = 32::numeric THEN 66::numeric ELSE (3::numeric + LENGTH(\(bytes)::text)::numeric + 2::numeric * \(bytes)) END"
            }
            return "CASE WHEN \(quoted) IS NULL THEN \(keyBytes + 1)::numeric ELSE \(keyBytes)::numeric + \(exactValueBytes) END"
        }
        guard !expressions.isEmpty else { return }
        let separators = max(columns.count - 1, 0)
        let remainingBytes = limits.maxSerializedBytes - serializedBytes
        let rows = try await connection.executeParameterized(
            "SELECT COALESCE(SUM((\(expressions.joined(separator: " + ")) + \(separators)::numeric)), 0::numeric) > \(remainingBytes)::numeric AS \"inventory_exceeds_bytes\" FROM \(SQLQuoting.identifier(table))",
            bindings: [], logger: logger
        )
        var exceedsByteLimit = false
        for try await row in rows {
            exceedsByteLimit = try row.makeRandomAccess()["inventory_exceeds_bytes"].decode(Bool.self, context: .default)
            break
        }
        guard !exceedsByteLimit else {
            throw InventorySnapshotError.byteLimitExceeded(limit: limits.maxSerializedBytes)
        }
    }
}
