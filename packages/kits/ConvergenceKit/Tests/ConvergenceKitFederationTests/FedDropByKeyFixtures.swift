// FedDropByKeyFixtures.swift: the drop-by-key tests' skew hold, pair reader, rollback error and refusal check.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

/// The fixed clock sample every hold in this file is stamped with.
let holdNow = Date(timeIntervalSince1970: 1_767_225_600)

/// Hold a future-schema record for (`table`, `rowKey`) at HLC `time`.
func hold(_ storage: any Storage, table: String, rowKey: UUID, time: Int64 = 1_000) async throws {
    let record = SyncRecord(
        table: table,
        event: .update,
        rowKey: rowKey,
        values: SyncValueMap(["note": .text("held")]),
        hlc: PackedHLC(HLC(physicalTime: time, logicalCount: 0, nodeID: 1)),
        schemaVersion: 2,
        kitID: "TestKit"
    )
    try await PendingSkewQueue.enqueue(
        record, to: storage, sideTable: FederationSyncEngine.pendingSkewTable, now: holdNow)
}

/// Every (table_name, row_key) pair in side table `table`, one element per row, sorted.
func pairs(_ storage: any Storage, in table: String) async throws -> [String] {
    let rows = try await storage.rowStore.query(table: table, where: nil)
    return rows.compactMap { row -> String? in
        guard case .text(let t) = row["table_name"], case .text(let key) = row["row_key"] else { return nil }
        return "\(t)/\(key)"
    }.sorted()
}

/// The error a transaction block throws to force a rollback.
struct ForcedRollback: Error {}

/// Whether `error` is the probe's refusal, `StorageError.invalidQuery` with its detail.
func isProbeInvalidQuery(_ error: StorageError) -> Bool {
    guard case .invalidQuery(let detail) = error else { return false }
    return detail == RowOpProbeStorage.refusalDetail
}
