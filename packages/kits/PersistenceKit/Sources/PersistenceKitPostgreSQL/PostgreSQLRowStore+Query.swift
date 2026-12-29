// PostgreSQLRowStore+Query.swift
//
// PostgreSQLRowStore query, full and column-projecting.

import Foundation
import PersistenceKit
import SubstrateTypes
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLRowStore {

    func query(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?
    ) async throws -> [StorageRow] {
        try await query(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: nil)
    }

    /// Column-projecting read: only the named `columns` are selected, decoded
    /// and returned; a nil or empty list is the full read. A pooled store and
    /// a transaction store are this one class, so both paths project.
    func query(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        columns: [String]?
    ) async throws -> [StorageRow] {
        let statement = try await selectStatement(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset,
            projection: columns)
        let _sql = statement.sql
        let _bindings = statement.bindings
        let _columns = statement.columns
        let _injectedKeyID = statement.injectedKeyID
        // Capture the encryption config and the table for the @Sendable
        // closure; the per-row decrypt seam reverses encryptedForWrite on
        // read (no-op for plaintext) and selects its protected columns by
        // table, so both values have to cross the closure boundary.
        let _encConfig = backend.encryptionConfig
        let _table = table
        return try await withConnection { conn in
            let pgRows = try await conn.executeParameterized(_sql, bindings: _bindings, logger: Logger(label: "pg.row.query"))
            var out: [StorageRow] = []
            for try await row in pgRows {
                var decoded = try decryptedForRead(decodeRow(row, columns: _columns, table: _table), table: _table, config: _encConfig)
                // Drop the keyID the SELECT added on the caller's behalf, so the
                // row carries exactly the columns that were asked for.
                if _injectedKeyID { decoded[rowCryptoKeyIDColumn] = nil }
                out.append(StorageRow(values: decoded))
            }
            return out
        }
    }
}
