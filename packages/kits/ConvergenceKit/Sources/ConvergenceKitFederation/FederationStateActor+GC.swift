// FederationStateActor+GC.swift
//
// FederationStateActor's daily tombstone GC of `_fed_sync_meta`.

import Foundation
import ConvergenceKit
import PersistenceKit
import SubstrateTypes

extension FederationStateActor {
    // MARK: - Tombstone GC
    //
    // pull() calls gcIfDue after each cycle and swallows its errors.
    //
    // The last-run time is a sentinel row in _fed_sync_meta (table_name
    // '_gc_state', primary_key '_tombstone_sweep'). Underscore names do not
    // collide with manifest tables, which use plain identifiers, and no new
    // side table or schema bump is needed. The ms value is wrapped as
    // `HLC(physicalTime: ms, logicalCount: 0, nodeID: 0)` so it uses the same
    // `sync_hlc_wire` codec as every row; a real HLC's nodeID is a claimed slot
    // in 1...15, so nodeID 0 marks the value as a sentinel.
    //
    // INVARIANT: SyncTombstone.gcRetentionSeconds (90 days) must strictly
    // exceed SlotLongInactivityWindow (30 days, SlotLongInactivityWindow.swift). A device
    // offline within that window must still find tombstone HLCs on reconnect,
    // or a stale insert resurrects a deleted row.

    private static let gcSentinelTableName  = "_gc_state"
    private static let gcSentinelPrimaryKey = "_tombstone_sweep"

    /// Run tombstone GC on `self.storage` when the daily interval has elapsed.
    func gcIfDue(nowMs: Int64) async throws {
        guard let storage else { return }
        try await gcIfDue(storage: storage, nowMs: nowMs)
    }

    /// The same, on explicit `storage`, so tests can run GC without `enable()`.
    func gcIfDue(storage: any Storage, nowMs: Int64) async throws {
        let lastGCMs = try await readFedLastGCMs(from: storage)
        guard (nowMs - lastGCMs) >= TombstoneGCSchedule.gcIntervalMs else { return }

        _ = try await TombstoneGC.compact(
            from: storage,
            sideTable: Self.fedSyncMetaTable,
            nowMillis: nowMs
        )
        try await writeFedLastGCMs(nowMs, to: storage)
    }

    private func readFedLastGCMs(from storage: any Storage) async throws -> Int64 {
        let rows = try await storage.rowStore.query(
            table: Self.fedSyncMetaTable,
            where: .and([
                .eq(Column(table: Self.fedSyncMetaTable, name: "table_name"),
                    .text(Self.gcSentinelTableName)),
                .eq(Column(table: Self.fedSyncMetaTable, name: "primary_key"),
                    .text(Self.gcSentinelPrimaryKey))
            ])
        )
        guard let row = rows.first,
              case .blob(let wire) = row["sync_hlc_wire"],
              let hlc = try? HLC(wireBytes: [UInt8](wire)) else {
            // No prior run: always due.
            return 0
        }
        return hlc.physicalTime
    }

    private func writeFedLastGCMs(_ ms: Int64, to storage: any Storage) async throws {
        // upsertSync stamps `.syncApply`, so recordOutbound never ships the
        // sentinel.
        let sentinelHLC = HLC(physicalTime: ms, logicalCount: 0, nodeID: 0)
        _ = try await storage.rowStore.upsertSync(
            table: Self.fedSyncMetaTable,
            values: [
                "table_name":     .text(Self.gcSentinelTableName),
                "primary_key":    .text(Self.gcSentinelPrimaryKey),
                "sync_hlc_wire":  .blob(Data(sentinelHLC.wireBytes)),
                "schema_version": .int(0),
                "kit_id":         .text(""),
                "is_deleted":     .int(0),
            ],
            conflictColumns: ["table_name", "primary_key"]
        )
    }
}
