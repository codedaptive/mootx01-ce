// OutboxStore+Remint.swift
//
// The generator overload of OutboxStore.remintAll: re-mints every pending
// outbox entry's HLC from a supplied generator. The public node-ID entry
// point, remintAll(from:newNodeID:nowMillis:), is in OutboxStore.swift.

import Foundation
import PersistenceKit
import SubstrateTypes

extension OutboxStore {

    /// `remintAll(from:newNodeID:nowMillis:)` with the generator supplied, so
    /// a caller can start from any clock state, including one with no successor.
    package static func remintAll(
        from storage: any Storage,
        generator: HLCGenerator,
        nowMillis: Int64
    ) async throws {
        var generator = generator
        // readBatch returns entries in ascending HLC order (oldest first).
        // Minting new HLCs in that order preserves relative ordering.
        let entries = try await readBatch(from: storage, limit: Int.max)
        for entry in entries {
            // Mint a fresh HLC under the generator's nodeID.
            let newHLC: HLC
            do {
                newHLC = try generator.send(now: nowMillis)
            } catch HLCError.counterExhausted {
                throw SyncError.hlcCounterExhausted
            }
            let reminted = OutboxEntry(
                id: UUID(),
                tableName: entry.tableName,
                rowKey: entry.rowKey,
                event: entry.event,
                valuesData: entry.valuesData,
                hlcWireBytes: Data(newHLC.wireBytes),
                // Preserve original enqueue time for observability (not for ordering).
                enqueuedAt: entry.enqueuedAt,
                retryCount: 0,
                isParked: false,
                // Preserve each column's captured write HLC, including its node ID:
                // re-enrollment re-mints the row HLC, not the individual edits.
                // Re-minting column HLCs would misrepresent those edits as newer
                // and could overwrite a peer's later per-column changes.
                columnHLCsData: entry.columnHLCsData
            )
            try await storage.transaction(isolation: .serializable) { transaction in
                _ = try await transaction.rowStore.deleteSync(
                    table: table,
                    where: .eq(Column(table: table, name: "id"), .uuid(entry.id))
                )
                guard try await !OutboundFenceStore.contains(
                    tableName: entry.tableName, rowKey: entry.rowKey,
                    in: transaction.rowStore, sideTable: CKSideSchema.outboundFenceTable
                ) else { return }
                try await append(entry: reminted, to: transaction.rowStore)
            }
        }
    }
}
