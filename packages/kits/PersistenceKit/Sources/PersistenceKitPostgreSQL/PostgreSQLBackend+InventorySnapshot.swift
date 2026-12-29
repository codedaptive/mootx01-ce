// PostgreSQLBackend+InventorySnapshot.swift
//
// PostgreSQLBackend inventory snapshot capture.

import Foundation
import SubstrateTypes
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLBackend {

    /// Uses one checked-out connection and a REPEATABLE READ transaction so
    /// drawers and nodes share one PostgreSQL visibility snapshot.
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        let connection = try await pool.acquire()
        do {
            try await connection.executeSimple(
                "BEGIN TRANSACTION ISOLATION LEVEL REPEATABLE READ",
                logger: logger
            )
            var serializedBytes = 0
            let drawers = try await boundedInventoryRows(
                table: InventorySnapshot.drawersTable,
                limits: limits,
                serializedBytes: &serializedBytes,
                connection: connection
            )
            let nodes = try await boundedInventoryRows(
                table: InventorySnapshot.nodesTable,
                limits: limits,
                serializedBytes: &serializedBytes,
                connection: connection
            )
            try await connection.executeSimple("COMMIT", logger: logger)
            await pool.release(connection)
            return InventorySnapshot(drawers: drawers, nodes: nodes)
        } catch {
            try? await connection.executeSimple("ROLLBACK", logger: logger)
            await pool.release(connection)
            throw error
        }
    }

    private func boundedInventoryRows(
        table: String,
        limits: InventorySnapshotLimits,
        serializedBytes: inout Int,
        connection: PostgresConnection
    ) async throws -> [StorageRow] {
        try validateSQLIdentifier(table)
        let columns = columns(for: table)
        guard !columns.isEmpty else {
            throw StorageError.invalidQuery(detail: "inventory snapshot: schema for \(table) not registered")
        }
        for column in columns { try validateSQLIdentifier(column.name) }
        try await preflightInventoryRows(
            table: table,
            columns: columns,
            limits: limits,
            serializedBytes: serializedBytes,
            connection: connection
        )
        let select = columns.map { "\"\($0.name)\"" }.joined(separator: ", ")
        let rows = try await connection.executeParameterized(
            "SELECT \(select) FROM \(SQLQuoting.identifier(table)) LIMIT \(limits.maxRowsPerTable + 1)",
            bindings: [],
            logger: logger
        )

        var captured: [StorageRow] = []
        for try await postgresRow in rows {
            guard captured.count < limits.maxRowsPerTable else {
                throw InventorySnapshotError.rowLimitExceeded(
                    table: table,
                    limit: limits.maxRowsPerTable
                )
            }
            inventorySnapshotFullRowMaterializations += 1
            let decoded = try decryptedForRead(
                try strictSnapshotRow(postgresRow, table: table, columns: columns),
                table: table,
                config: encryptionConfig
            )
            let row = StorageRow(values: decoded)
            let rowBytes = InventorySnapshot.serializedByteCount(of: row)
            guard rowBytes <= limits.maxSerializedBytes - serializedBytes else {
                throw InventorySnapshotError.byteLimitExceeded(limit: limits.maxSerializedBytes)
            }
            serializedBytes += rowBytes
            captured.append(row)
        }
        return captured
    }
}
