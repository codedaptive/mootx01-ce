// PostgreSQLBackend+DatasetDropTable.swift
//
// PostgreSQLBackend dataset table drop.

import Foundation
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLBackend {

    // MARK: dropDatasetTable

    /// Drop the dataset backing table (DROP TABLE IF EXISTS — idempotent).
    /// Removes the cached schema so a subsequent `createDataset` starts clean.
    func dropDatasetTable(id: UUID) async throws {
        let tableName = datasetTableName(id)
        let conn = try await pool.acquire()
        defer { Task { await pool.release(conn) } }
        try await conn.executeSimple(
            "DROP TABLE IF EXISTS \(SQLQuoting.identifier(tableName))", logger: logger
        )
        datasetSchemas.removeValue(forKey: tableName)
    }
}
