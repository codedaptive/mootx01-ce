// ApplyInbound.swift
//
// Conflict-policy apply switch for CloudKitStateActor. Dispatches
// each inbound DecodedRecord to the correct persistence strategy
// based on the SyncedTable's configured ConflictPolicy.
// Over 150 lines: one function, `applyInbound`, and its private helper
// `cachedOrReadSyncHLC`, kept whole (a conversion makes no logic edit).

import Foundation
import MootProductIdentity
import ConvergenceKit
import PersistenceKit
import SubstrateTypes
import os

// File-scoped logger for apply-inbound diagnostics. Uses the same subsystem
// and category as the parent actor so all CloudKit engine events appear
// under one filter in Console.app.
private let applyLogger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "ConvergenceKitCloudKit.Engine")

extension CloudKitStateActor {

    // Internal (not private) so the LWW tests can call it directly
    // via @testable import without going through the CloudKit stack.
    //
    // `preloadedSyncHLCs`: optional map of "\(table)|\(rowKey.uuidString)" → HLC,
    // produced by SyncMetaStore.readSyncHLCs(batch:) in PullCycle.pull() before the
    // apply loop. It holds pre-batch stamps, so pull passes it only for a row's first
    // record in the batch and nil for a repeated row. When present, the upsert gates'
    // _ck_sync_meta lookups consult the map instead of issuing a per-row query. The
    // `.lastWriterWinsByHLC` tombstone arm does not use the map: it reads the stamp
    // and `is_deleted` inside its transaction.
    //
    // With nil (a repeated row in pull, skew replay, most direct tests) the gates
    // read `_ck_sync_meta` per row through readSyncHLC.
    func applyInbound(
        _ decoded: DecodedRecord,
        syncedTable: SyncedTable,
        storage: any Storage,
        preloadedSyncHLCs: [String: HLC]? = nil
    ) async throws {
        // All writes use the sync-tagged variants (upsertSync / insertSync /
        // deleteSync) so the emitted TableChange carries origin: .syncApply.
        // CloudKitStateActor's recordOutbound discards .syncApply changes,
        // preventing the echo loop (I-10).

        // Tombstones follow the table's deletion policy. Row- and field-level
        // LWW persist the delete HLC in _ck_sync_meta, so their later stale-insert
        // gates still work after the application row is gone. appendOnly with
        // allowsTombstones uses row-level LWW. remoteWins deletes without an HLC
        // gate or tombstone-HLC write; the remaining policies silently skip deletes.
        if decoded.isTombstone {
            let deletionPolicy: ConflictPolicy = syncedTable.conflictPolicy == .appendOnly && syncedTable.allowsTombstones
                ? .lastWriterWinsByHLC : syncedTable.conflictPolicy
            switch deletionPolicy {
            case .appendOnly:
                // Append-only tables are write-once; silently reject remote deletes.
                return
            case .localWins:
                // Local state is authoritative; silently reject remote deletes.
                return
            case .remoteWins:
                // Remote delete wins unconditionally. The delete and required
                // outbox purge share one transaction so a wrapper that splits
                // the delete per matched row (GLK's DerivationSyncStorage) commits
                // all of it or none. An applying-delete refusal (LocusKit's S-3
                // seam refuses a peer's erase of a drawer this device holds as
                // ever accepted) is thrown and counted as a conflict by pull.
                let predicate = SyncRowIdentity.predicate(table: decoded.table, column: syncedTable.primaryKeyColumn, rowKey: decoded.rowKey)
                try await storage.transaction(isolation: .serializable) { txn in
                    _ = try await txn.rowStore.deleteSync(table: decoded.table, where: predicate)
                    try await self.purgeSupersededOutboxEntries(decoded, in: txn)
                }
                // Purge the skew-queue entries older than this tombstone and the parked
                // outbox entries for this row. remoteWins has no HLC gate, so the tombstone
                // applies unconditionally and what it supersedes goes with it.
                let tombstoneHLCRW = PackedHLC(decoded.syncMeta.hlc)
                _ = try? await PendingSkewQueue.deleteMatchingOlderThan(
                    tableName: decoded.table, rowKey: decoded.rowKey,
                    tombstoneHLC: tombstoneHLCRW,
                    from: storage, sideTable: CKSideSchema.pendingSkewTable)
                _ = try? await OutboxStore.deleteMatchingParked(
                    tableName: decoded.table, rowKey: decoded.rowKey.uuidString, from: storage)
            case .lastWriterWinsByHLC:
                // Applies or drops by the stored stamp: CloudKitStateActor+ApplyLWWInboundDelete.swift.
                try await applyLWWInboundDelete(decoded, syncedTable: syncedTable, storage: storage)

            case .fieldLevelLWW:
                // Tombstone interplay: edit-beats-delete rule.
                // The tombstone wins only when its HLC is >= ALL local per-column
                // HLCs. If any column was written after the delete (local column HLC
                // > tombstone HLC), the row survives. A read error is a
                // `transportFailure` (`InboundApplyRead`), never a refusal.
                let localColumnHLCs = try await InboundApplyRead.run(table: CKSideSchema.syncMetaColsTable) {
                    try await ColumnHLCStore.readAll(
                        from: storage, sideTable: CKSideSchema.syncMetaColsTable,
                        tableName: decoded.table, primaryKey: decoded.rowKey)
                }
                let tombstoneHLC = PackedHLC(decoded.syncMeta.hlc)
                if !FieldLWWMerge.tombstoneWins(
                    tombstoneHLC: tombstoneHLC, localColumnHLCs: localColumnHLCs) {
                    return // edit-beats-delete: a local column was written later
                }
                // Tombstone wins: hard-delete the row and clear column HLC side table.
                let predicate = SyncRowIdentity.predicate(table: decoded.table, column: syncedTable.primaryKeyColumn, rowKey: decoded.rowKey)
                // The hard-delete, column-HLC clear, row-grain tombstone-HLC write
                // and required outbox purge share one transaction. Otherwise a crash
                // could leave column-HLC entries or stale outbound payloads behind a
                // deleted row, or no tombstone HLC for the stale-resurrect guard.
                //
                // A failed or refused delete throws out of the block, so nothing in it
                // commits and the pull loop counts the record as a conflict (LocusKit's
                // S-3 seam). The column-HLC clear stays best-effort
                // (`try?`). Where a failed clear leaves the transaction open (SQLite after
                // an ordinary error, InMemory) it is tolerated. Where it ends the
                // transaction (PostgreSQL always, SQLite after a full disk or I/O error),
                // the next write and the COMMIT fail with `transactionEnded` and nothing
                // in the block commits (PERSISTENCEKIT_SPEC B-2c).
                try await storage.transaction(isolation: .serializable) { txn in
                    _ = try await txn.rowStore.deleteSync(table: decoded.table, where: predicate)
                    // Clear column-grain side table entries — row is gone.
                    try? await ColumnHLCStore.clearAll(
                        from: txn, sideTable: CKSideSchema.syncMetaColsTable,
                        tableName: decoded.table, primaryKey: decoded.rowKey)
                    // Persist the tombstone HLC, which the stale-resurrect guard reads.
                    try await self.writeTombstoneHLC(
                        storage: txn, table: decoded.table,
                        primaryKey: decoded.rowKey,
                        hlc: decoded.syncMeta.hlc, schemaVersion: decoded.syncMeta.schemaVersion,
                        kitID: decoded.syncMeta.kitID)
                    try await self.purgeSupersededOutboxEntries(decoded, in: txn)
                }
                // Purge the skew-queue and parked-outbox payloads for this row. The
                // tombstoneHLC is already declared above in this arm, so reuse it.
                // These purges stay outside the transaction, as in `applyLWWInboundDelete`.
                _ = try? await PendingSkewQueue.deleteMatchingOlderThan(
                    tableName: decoded.table, rowKey: decoded.rowKey,
                    tombstoneHLC: tombstoneHLC,
                    from: storage, sideTable: CKSideSchema.pendingSkewTable)
                _ = try? await OutboxStore.deleteMatchingParked(
                    tableName: decoded.table, rowKey: decoded.rowKey.uuidString, from: storage)
            }
            return
        }

        // Normal (non-tombstone) apply path.

        // Inbound projection: drop excluded columns before the conflict-policy switch.
        // A peer on a different manifest version may send columns this manifest marks
        // excluded. Writing them would overwrite locally computed derived values with
        // stale remote copies.
        var inboundValues: [String: TypedValue]
        if !syncedTable.excludedColumns.isEmpty {
            let droppedKeys = decoded.values.keys.filter { syncedTable.excludedColumns.contains($0) }
            if !droppedKeys.isEmpty {
                let keyList = droppedKeys.sorted().joined(separator: ", ")
                applyLogger.warning("inbound projection: dropping \(droppedKeys.count) excluded column(s) for table '\(syncedTable.name)': \(keyList)")
            }
            inboundValues = Projection.outboundStrip(
                values: decoded.values,
                excluded: syncedTable.excludedColumns
            )
        } else {
            inboundValues = decoded.values
        }

        let primaryKey = try SyncRowIdentity.primaryKey(
            inboundValues[syncedTable.primaryKeyColumn], rowKey: decoded.rowKey)
        inboundValues[syncedTable.primaryKeyColumn] = primaryKey

        switch syncedTable.conflictPolicy {
        case .appendOnly:
            // Insert-if-absent (SPEC B-4, Playground Rule 2): a row once
            // written is never changed by a remote record. A non-tombstone
            // record for a row this estate holds writes nothing and returns
            // normally, whether its values match the held row or not.
            if syncedTable.allowsTombstones {
                // A record at or below the recorded tombstone HLC does not
                // resurrect the deleted row.
                let localHLC = try await cachedOrReadSyncHLC(table: decoded.table, rowKey: decoded.rowKey,
                    pkColumn: syncedTable.primaryKeyColumn, storage: storage, preloaded: preloadedSyncHLCs)
                if let localHLC, decoded.hlc <= localHLC { return }
            }
            // The existence read fails as a `transportFailure`
            // (`InboundApplyRead`), never as a refusal, so it is never read
            // as "no row".
            let existing = try await InboundApplyRead.run(table: decoded.table) {
                try await storage.rowStore.query(table: decoded.table,
                    where: SyncRowIdentity.predicate(table: decoded.table, column: syncedTable.primaryKeyColumn, rowKey: decoded.rowKey, primaryKey: primaryKey),
                    orderBy: [], limit: 1, offset: nil)
            }
            if !existing.isEmpty { return }
            // A plain insert, never an upsert. With tombstones it commits with
            // its sync-HLC stamp in one transaction, so a later record for this
            // row in the same pull gates on it. A local insert of the same key
            // landing between the existence read and this write fails it with
            // `duplicateKey` (rethrown after rollback; the stamp is never
            // reached), which the pull loop counts as one conflict, and the
            // local row is not overwritten.
            if syncedTable.allowsTombstones {
                let inboundValuesForInsert = inboundValues
                try await storage.transaction(isolation: .serializable) { txn in
                    _ = try await txn.rowStore.insertSync(table: decoded.table, values: inboundValuesForInsert)
                    try await self.writeSyncHLC(
                        storage: txn, table: decoded.table,
                        primaryKey: decoded.rowKey, pkColumn: syncedTable.primaryKeyColumn,
                        hlc: decoded.syncMeta.hlc, schemaVersion: decoded.syncMeta.schemaVersion,
                        kitID: decoded.syncMeta.kitID)
                }
            } else {
                _ = try await storage.rowStore.insertSync(table: decoded.table, values: inboundValues)
            }

        case .lastWriterWinsByHLC:
            // LWW comparison reads the persisted HLC from the _ck_sync_meta side
            // table. If the remote HLC is older than the local HLC, the remote record
            // is skipped (the local row is newer). The side table entry exists even
            // after a delete (tombstone HLC), so a stale resurrect is also gated.
            let localHLC = try await cachedOrReadSyncHLC(
                table: decoded.table, rowKey: decoded.rowKey,
                pkColumn: syncedTable.primaryKeyColumn,
                storage: storage, preloaded: preloadedSyncHLCs)
            if let localHLC, decoded.hlc < localHLC {
                return // local is newer — skip remote
            }
            // The value upsert, sync-HLC write and required outbox purge commit
            // together, so a crash cannot leave a committed value with stale HLC
            // bookkeeping or a superseded outbound write that could undo it.
            //
            // `inboundValues` is snapshotted into a `let` here (rather than captured
            // directly) because it is a `var` — a `var` cannot be captured by the
            // `@Sendable` transaction closure below (Swift 6 strict concurrency).
            let inboundValuesForWrite = inboundValues
            try await storage.transaction(isolation: .serializable) { txn in
                _ = try await txn.rowStore.upsertSync(
                    table: decoded.table,
                    values: inboundValuesForWrite,
                    conflictColumns: [syncedTable.primaryKeyColumn]
                )
                // Persist the sync HLC in the side table for future comparisons.
                try await self.writeSyncHLC(
                    storage: txn, table: decoded.table,
                    primaryKey: decoded.rowKey, pkColumn: syncedTable.primaryKeyColumn,
                    hlc: decoded.syncMeta.hlc, schemaVersion: decoded.syncMeta.schemaVersion,
                    kitID: decoded.syncMeta.kitID)
                try await self.purgeSupersededOutboxEntries(decoded, in: txn)
            }

        case .remoteWins:
            // The upsert and the required outbox purge commit together: push has
            // no HLC gate, so leaving an older queued write could undo this one.
            let inboundValuesForWrite = inboundValues
            try await storage.transaction(isolation: .serializable) { txn in
                _ = try await txn.rowStore.upsertSync(
                    table: decoded.table,
                    values: inboundValuesForWrite,
                    conflictColumns: [syncedTable.primaryKeyColumn]
                )
                try await self.purgeSupersededOutboxEntries(decoded, in: txn)
            }

        case .localWins:
            // Insert only when no local row exists. An error from the count,
            // a refusal included, throws out of applyInbound as a
            // `transportFailure` (`InboundApplyRead`), so it is never read as
            // "no row": the pull counts a conflict, and skew replay keeps the
            // held record queued.
            let existing = try await InboundApplyRead.run(table: decoded.table) {
                try await storage.rowStore.count(
                    table: decoded.table,
                    where: SyncRowIdentity.predicate(table: decoded.table, column: syncedTable.primaryKeyColumn, rowKey: decoded.rowKey, primaryKey: primaryKey)
                )
            }
            if existing == 0 {
                _ = try await storage.rowStore.insertSync(table: decoded.table, values: inboundValues)
            }

        case .fieldLevelLWW:
            // Reject a stale edit that predates a recorded row-grain tombstone. Without
            // this, a column's absence from ColumnHLCStore (either never written, or wiped
            // by the tombstone arm's ColumnHLCStore.clearAll) looks the same to
            // FieldLWWMerge.merge. Its "no local HLC recorded" fallback would treat the
            // stale edit as a first write and apply it, resurrecting a deleted row.
            // Trigger-agnostic: reproducible via ordinary clock skew or a 3-device race,
            // no crash required.
            //
            // Strict `<` — matching the `.lastWriterWinsByHLC` strict-`<` gates (the
            // live-stamp drop in `applyLWWInboundDelete` and the normal-apply gate above):
            // an edit STRICTLY older than the tombstone is rejected; an edit at
            // or after the tombstone HLC proceeds to a normal apply below,
            // correctly resurrecting the row when the edit is a genuine
            // post-delete revival. Getting this boundary wrong in either
            // direction is a data-loss bug (over-reject) or a zombie-row bug
            // (under-reject) — both directions are covered by dedicated tests.
            if let tombstoneHLC = try await readTombstoneHLC(
                storage: storage, table: decoded.table, primaryKey: decoded.rowKey),
               decoded.hlc < tombstoneHLC {
                return // stale-before-tombstone edit — row stays deleted, no resurrection
            }

            // Also update the row-grain HLC in _ck_sync_meta when this record's
            // row HLC is newer. This guards against stale-resurrect at the row grain
            // when a peer sends a delete for this row after a fieldLevelLWW write.
            // Read BEFORE the write transaction below — this decision is independent
            // of (does not read back) any of the writes the transaction makes.
            let existingRowHLC = try await cachedOrReadSyncHLC(
                table: decoded.table, rowKey: decoded.rowKey,
                pkColumn: syncedTable.primaryKeyColumn,
                storage: storage, preloaded: preloadedSyncHLCs)
            let rowHLCIsNewer = existingRowHLC == nil || decoded.hlc > (existingRowHLC ?? decoded.hlc)

            // Snapshot the mutable body for the Sendable transaction closure.
            let incomingValues = inboundValues
            // Row existence, merge and writes share one transaction. An absent
            // row must receive the whole body even if stale column stamps remain.
            try await storage.transaction(isolation: .serializable) { txn in
                let heldRows = try await InboundApplyRead.run(table: decoded.table) {
                    try await txn.rowStore.query(table: decoded.table,
                        where: SyncRowIdentity.predicate(table: decoded.table,
                            column: syncedTable.primaryKeyColumn, rowKey: decoded.rowKey,
                            primaryKey: primaryKey),
                        orderBy: [], limit: 1, offset: nil)
                }
                let localColumnHLCs = if heldRows.isEmpty {
                    ColumnHLCMap()
                } else {
                    try await InboundApplyRead.run(table: CKSideSchema.syncMetaColsTable) {
                        try await ColumnHLCStore.readAll(
                            from: txn, sideTable: CKSideSchema.syncMetaColsTable,
                            tableName: decoded.table, primaryKey: decoded.rowKey)
                    }
                }
                let (columnsToApply, updatedColumnHLCs) = FieldLWWMerge.merge(
                    incomingValues: incomingValues,
                    incomingColumnHLCs: decoded.columnHLCs,
                    incomingRowHLC: PackedHLC(decoded.syncMeta.hlc),
                    localColumnHLCs: localColumnHLCs
                )
                if !columnsToApply.isEmpty {
                    if heldRows.isEmpty {
                        // Required cleanup: leftover stamps cannot belong to the recreated row.
                        try await ColumnHLCStore.clearAll(
                            from: txn, sideTable: CKSideSchema.syncMetaColsTable,
                            tableName: decoded.table, primaryKey: decoded.rowKey)
                    }
                    // SQLite checks NOT NULL columns before resolving an upsert conflict.
                    // Carry the held row forward, overlaying only the winning columns.
                    var upsertValues = heldRows.first?.values ?? [:]
                    upsertValues.merge(columnsToApply) { _, incoming in incoming }
                    upsertValues[syncedTable.primaryKeyColumn] = primaryKey
                    _ = try await txn.rowStore.upsertSync(
                        table: decoded.table,
                        values: upsertValues,
                        conflictColumns: [syncedTable.primaryKeyColumn]
                    )
                }

                // Persist the merged stamps, preserving local stamps for skipped columns.
                // An applied body column without an incoming stamp stays unstamped.
                if !updatedColumnHLCs.isEmpty {
                    try await ColumnHLCStore.writeAll(
                        map: updatedColumnHLCs,
                        to: txn, sideTable: CKSideSchema.syncMetaColsTable,
                        tableName: decoded.table, primaryKey: decoded.rowKey)
                }

                if rowHLCIsNewer {
                    try await self.writeSyncHLC(
                        storage: txn, table: decoded.table,
                        primaryKey: decoded.rowKey, pkColumn: syncedTable.primaryKeyColumn,
                        hlc: decoded.syncMeta.hlc, schemaVersion: decoded.syncMeta.schemaVersion,
                        kitID: decoded.syncMeta.kitID)
                }
            }
        }
    }

    // MARK: - Helpers

    /// Return the sync HLC for (table, rowKey) from the preloaded map when available,
    /// falling back to a per-row `_ck_sync_meta` query when the map is absent.
    ///
    /// WHY this indirection:
    /// The pull cycle pre-loads `_ck_sync_meta` for the batch via
    /// `readSyncHLCs(batch:)` (one query) and passes the result as
    /// `preloadedSyncHLCs` for a row's first record in the batch, nil for a repeated
    /// row. Inside `applyInbound`, the three LWW-gated upsert paths
    /// (appendOnly with tombstones, lastWriterWinsByHLC, fieldLevelLWW) call this
    /// helper instead of `readSyncHLC` directly, so a first record pays no extra
    /// query, while nil (a repeated row, tests, skew replay) reads the row's
    /// current stamp with `readSyncHLC`.
    ///
    /// Key format mirrors `readSyncHLCs`: `"\(table)|\(rowKey.uuidString)"`.
    private func cachedOrReadSyncHLC(
        table: String, rowKey: UUID, pkColumn: String,
        storage: any Storage,
        preloaded: [String: HLC]?
    ) async throws -> HLC? {
        if let preloaded {
            // Key absent → no entry in _ck_sync_meta (same semantic as nil from readSyncHLC).
            return preloaded["\(table)|\(rowKey.uuidString)"]
        }
        return try await readSyncHLC(storage: storage, table: table, primaryKey: rowKey, pkColumn: pkColumn)
    }
}
