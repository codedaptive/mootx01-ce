// SQLiteBackend+InventorySnapshot.swift
//
// The backend's bounded inventory snapshot read.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    /// Waits for any caller-owned transaction to finish, then performs both
    /// reads synchronously on this actor's sole connection inside one SQLite
    /// read transaction. No await occurs after BEGIN, so no other backend
    /// operation can interleave with the two table reads.
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try refuseNestedTransaction(operation: "inventory snapshot")
        try await acquireGate()
        defer { releaseGate() }

        try connection.exec("BEGIN")
        do {
            var serializedBytes = 0
            let drawers = try boundedInventoryRows(
                table: InventorySnapshot.drawersTable,
                limits: limits,
                serializedBytes: &serializedBytes
            )
            let nodes = try boundedInventoryRows(
                table: InventorySnapshot.nodesTable,
                limits: limits,
                serializedBytes: &serializedBytes
            )
            try connection.exec("COMMIT")
            return InventorySnapshot(drawers: drawers, nodes: nodes)
        } catch {
            try? connection.exec("ROLLBACK")
            throw error
        }
    }

    private func boundedInventoryRows(
        table: String,
        limits: InventorySnapshotLimits,
        serializedBytes: inout Int
    ) throws -> [StorageRow] {
        try validateSQLIdentifier(table)
        guard let schema = tableDeclarations[table]?.table else {
            throw StorageError.invalidQuery(detail: "inventory snapshot: schema for \(table) not registered")
        }
        try preflightInventoryRows(
            table: table,
            schema: schema,
            limits: limits,
            serializedBytes: serializedBytes
        )
        let statement = try connection.prepareCached(
            "SELECT * FROM \(SQLQuoting.identifier(table)) LIMIT \(limits.maxRowsPerTable + 1)"
        )
        defer { statement.finalize() }

        var rows: [StorageRow] = []
        while try statement.step() {
            let columnCount = statement.columnCount()
            guard rows.count < limits.maxRowsPerTable else {
                throw InventorySnapshotError.rowLimitExceeded(
                    table: table,
                    limit: limits.maxRowsPerTable
                )
            }
            inventorySnapshotFullRowMaterializations += 1
            var values: [String: TypedValue] = [:]
            for index in 0..<columnCount {
                let name = statement.columnName(index)
                values[name] = try readColumn(
                    stmt: statement,
                    index: index,
                    schema: schema,
                    columnName: name,
                    table: table
                )
            }
            let decoded = try decryptedForRead(values, table: table, config: encryptionConfig)
            let row = StorageRow(values: decoded)
            let rowBytes = InventorySnapshot.serializedByteCount(of: row)
            guard rowBytes <= limits.maxSerializedBytes - serializedBytes else {
                throw InventorySnapshotError.byteLimitExceeded(limit: limits.maxSerializedBytes)
            }
            serializedBytes += rowBytes
            rows.append(row)
        }
        return rows
    }
}
