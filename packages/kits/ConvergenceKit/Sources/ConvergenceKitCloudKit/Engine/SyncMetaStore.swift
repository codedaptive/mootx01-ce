// SyncMetaStore.swift
//
// _ck_sync_meta side table management for CloudKitStateActor.
// Provides the ensure and read operations for the HLC-keyed row
// metadata used by the lastWriterWinsByHLC conflict policy. The writes are in
// CloudKitStateActor+WriteSyncHLC.swift and CloudKitStateActor+WriteTombstoneHLC.swift.
//
// Reads and writes the full-width `sync_hlc_wire` BLOB (HLC.wireBytes), not the
// legacy packed `sync_hlc` column. CKSideSchema.ensure(storage:) is schema-only and
// does not fill `sync_hlc_wire`. A NULL wire reads as no HLC; no function here falls
// back to `sync_hlc`.

import Foundation
import ConvergenceKit
import PersistenceKit
import SubstrateTypes

// MARK: - Sync metadata side table

extension CloudKitStateActor {

    /// Side table name. The declaration lives in CKSideSchema (B-12
    /// governance); this alias keeps local read/write helpers readable.
    static let syncMetaTable = CKSideSchema.syncMetaTable

    /// Ensure ALL ConvergenceKit side tables exist. Delegates to CKSideSchema,
    /// which owns the one SchemaDeclaration for every ConvergenceKit side table.
    /// See CKSideSchema.swift for the governance rationale.
    ///
    /// Tests call this wrapper. The enable path calls CKSideSchema.ensure directly.
    static func ensureSyncMetaTable(storage: any Storage) async throws {
        try await CKSideSchema.ensure(storage: storage)
    }

    /// Read the persisted sync HLC for a specific row.
    ///
    /// Single-row path, used by `cachedOrReadSyncHLC` in ApplyInbound when no
    /// preloaded map is passed. The pull loop reads a whole batch with
    /// `readSyncHLCs(batch:)` instead, except for a repeated row, which reads
    /// here. A read error is rethrown as
    /// `SyncError.transportFailure` (`InboundApplyRead`), so skew replay keeps
    /// the held record queued.
    func readSyncHLC(
        storage: any Storage, table: String, primaryKey: UUID, pkColumn: String
    ) async throws -> HLC? {
        try await readSyncHLC(rowStore: storage.rowStore, table: table, primaryKey: primaryKey)
    }

    /// Read the row-grain tombstone HLC for a specific row, ONLY if that row is
    /// currently tombstoned (`is_deleted == 1`). Returns `nil` when there is no
    /// `_ck_sync_meta` entry, or when the entry exists but the row is live. In
    /// both cases there is no active tombstone to gate against.
    ///
    /// `ApplyInbound`'s `.fieldLevelLWW` normal-apply arm cannot tell from
    /// `ColumnHLCStore` alone whether a missing column means "never written" or
    /// "history cleared by a tombstone" (`ColumnHLCStore.clearAll`, run when a
    /// tombstone wins). Without this row-grain check, a stale edit that predates a
    /// delete looks like a first write and resurrects the row. The row-grain
    /// tombstone HLC survives the delete for this purpose.
    ///
    /// Distinct from `readSyncHLC`, which returns the row-grain HLC unconditionally.
    /// `.lastWriterWinsByHLC`'s upsert gate uses that value, since one whole-row
    /// comparison is the right gate there. Its tombstone arm reads the stored
    /// tombstone first and the live stamp only when there is none (a delete below
    /// a live stamp drops, below a tombstone stamp applies).
    /// `.fieldLevelLWW` must gate only on the tombstone case:
    /// gating its column merge on the unconditional row HLC would reject a legitimate
    /// edit to a different column, because some other column in the row was touched
    /// more recently.
    ///
    /// A read error is rethrown as `SyncError.transportFailure`
    /// (`InboundApplyRead`), so skew replay keeps the held record queued.
    func readTombstoneHLC(
        storage: any Storage, table: String, primaryKey: UUID
    ) async throws -> HLC? {
        try await readTombstoneHLC(rowStore: storage.rowStore, table: table, primaryKey: primaryKey)
    }

    /// Batch-read sync HLCs for a set of (table, rowKey) pairs in one query.
    ///
    /// Used by `PullCycle.pull()` to pre-load `_ck_sync_meta` for the entire
    /// inbound batch before the per-record apply loop. That turns O(N) storage
    /// queries per pull into one query plus O(N) in-memory lookups. The map holds
    /// pre-batch stamps, so pull uses it only for a row's first record.
    ///
    /// - Returns: A dictionary keyed by `"\(table)|\(rowKey.uuidString)"`.
    ///   A key's presence means a sync HLC was found; absent key means no entry
    ///   (equivalent to `nil` from `readSyncHLC`).
    ///
    /// - Note: The query uses `primary_key IN [...]` so it fetches in one round-trip.
    ///   Results are then grouped by `(table_name, primary_key)` in Swift for
    ///   correctness across tables that share a row UUID (extremely unlikely in
    ///   practice, but the composite primary key of `_ck_sync_meta` requires it).
    func readSyncHLCs(
        batch: [(table: String, rowKey: UUID)],
        storage: any Storage
    ) async throws -> [String: HLC] {
        guard !batch.isEmpty else { return [:] }

        // One primary_key value per batch entry. Repeats are harmless in an IN clause.
        let primaryKeyValues = batch.map { TypedValue.text($0.rowKey.uuidString) }

        // One query: WHERE primary_key IN (...). Rows from different tables that
        // happen to share the same UUID are filtered by table_name in Swift below.
        let rows = try await storage.rowStore.query(
            table: Self.syncMetaTable,
            where: .in(Column(table: Self.syncMetaTable, name: "primary_key"), primaryKeyValues)
        )

        // Build the result dictionary. Key format: "\(table_name)|\(primary_key)".
        var result: [String: HLC] = [:]
        for row in rows {
            guard
                case .text(let tableName)  = row["table_name"],
                case .text(let primaryKey) = row["primary_key"],
                case .blob(let wire)       = row["sync_hlc_wire"],
                let hlc = try? HLC(wireBytes: [UInt8](wire))
            else { continue }
            let key = "\(tableName)|\(primaryKey)"
            result[key] = hlc
        }
        return result
    }
}
