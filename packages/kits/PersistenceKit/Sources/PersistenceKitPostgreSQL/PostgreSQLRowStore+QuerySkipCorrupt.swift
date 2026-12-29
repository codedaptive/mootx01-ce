// PostgreSQLRowStore+QuerySkipCorrupt.swift
//
// PostgreSQLRowStore lenient corpus scan.

import Foundation
import PersistenceKit
import SubstrateTypes
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLRowStore {
    func querySkipCorrupt(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        columns: [String]?
    ) async throws -> (rows: [StorageRow], skipped: Int) {
        let statement = try await selectStatement(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset,
            projection: columns)
        let _sql = statement.sql
        let _bindings = statement.bindings
        let _columns = statement.columns
        let _injectedKeyID = statement.injectedKeyID
        let _encConfig = backend.encryptionConfig
        let _table = table
        let _sink = await backend.skipSummarySink ?? logPostgresSkipSummary
        return try await withConnection { conn in
            var log = LenientScanSkipLog(table: _table, sink: _sink)
            defer { log.emit() }
            let pgRows = try await conn.executeParameterized(_sql, bindings: _bindings, logger: Logger(label: "pg.row.query"))
            var out: [StorageRow] = []
            var skipped = 0
            for try await row in pgRows {
                let values: [String: TypedValue]
                do {
                    values = try decodeRow(row, columns: _columns, table: _table)
                } catch StorageError.corruptStoredValue(_, let c, let detail) {
                    let cell = postgresSkippedCell(storedText: detail)
                    log.record(column: c, failure: cell.failure, outOfRangeTimestamp: cell.outOfRangeTimestamp)
                    skipped += 1
                    continue
                }
                var decoded = try decryptedForRead(values, table: _table, config: _encConfig)
                if _injectedKeyID { decoded[rowCryptoKeyIDColumn] = nil }
                out.append(StorageRow(values: decoded))
            }
            return (out, skipped)
        }
    }
}
