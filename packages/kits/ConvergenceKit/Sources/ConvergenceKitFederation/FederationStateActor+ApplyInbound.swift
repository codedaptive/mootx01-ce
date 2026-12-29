// FederationStateActor+ApplyInbound.swift
//
// FederationStateActor's apply of one inbound SyncRecord.
// Over 150 lines: applyInbound is one method of 313 lines, and
// splitting a method body is a logic change, not a file split.

import MootProductIdentity
import ConvergenceKit
import PersistenceKit
import os

private let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "ConvergenceKitFederation.Engine")

extension FederationStateActor {
    /// Apply one inbound SyncRecord to local storage.
    ///
    /// The sync HLC lives in the `_fed_sync_meta` side table, not in the row,
    /// so a deleted row's tombstone HLC survives and blocks a stale re-insert.
    ///
    /// Tombstones dispatch first, then event kind by conflict policy. Internal
    /// so the LWW tests can call it through `@testable import`.
    ///
    /// The `cloudKitOutboxGeneration:` argument is the actor's generation
    /// that `enable` or `pull` captured with `storage`; the parked-outbox
    /// purge uses the enable's cached attach state only while it is still
    /// current. nil, for a direct call, takes the generation current at entry.
    func applyInbound(
        _ record: SyncRecord,
        syncedTable: SyncedTable,
        storage: any Storage,
        cloudKitOutboxGeneration capturedGeneration: UInt64? = nil
    ) async throws {
        let generation = capturedGeneration ?? cloudKitOutboxGeneration
        // Every write uses the sync-tagged variants, so the TableChange carries
        // `.syncApply` and recordOutbound drops it (I-10).
        let isTombstone = record.syncDeleted == true || record.event == .delete
        if isTombstone {
            let predicate: StoragePredicate = SyncRowIdentity.predicate(table: record.table, column: syncedTable.primaryKeyColumn, rowKey: record.rowKey)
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
                // Remote delete wins without an HLC gate. One transaction, so a
                // wrapper that splits the delete per row (GLK's
                // DerivationSyncStorage) commits all or none. A storage refusal
                // (LocusKit's S-3 seam) throws and the pull counts a conflict.
                try await storage.transaction(isolation: .serializable) { txn in
                    _ = try await txn.rowStore.deleteSync(table: record.table, where: predicate)
                }
                _ = try? await PendingSkewQueue.deleteMatchingOlderThan(
                    tableName: record.table, rowKey: record.rowKey,
                    tombstoneHLC: record.hlc,
                    from: storage, sideTable: Self.fedPendingSkewTable)
                try await purgeParkedCloudKitOutbox(for: record, storage: storage, generation: generation)
            case .lastWriterWinsByHLC:
                // HLC gate: a stale delete must not remove a newer live local
                // row. A stored tombstone stamp does not gate an incoming
                // delete: the stamp records a local delete, not that the row is
                // gone, so the delete applies even below it and the larger
                // tombstone HLC is kept.
                let deleteHLC = record.hlc.asHLC
                let localHLC = try await readFedSyncHLC(
                    storage: storage, table: record.table, primaryKey: record.rowKey)
                let localTombstoneHLC = try await readFedTombstoneHLC(
                    storage: storage, table: record.table, primaryKey: record.rowKey)
                if localTombstoneHLC == nil, let localHLC, deleteHLC < localHLC {
                    return // stale delete — local live row is newer
                }
                let isBelowStoredTombstone = localTombstoneHLC.map { deleteHLC < $0 } ?? false
                // Delete and tombstone HLC commit as one transaction: a crash
                // between them would leave no tombstone HLC, and a later stale
                // insert would resurrect the row. A refused delete (LocusKit's
                // S-3 seam: a peer erasing a drawer this device holds as ever
                // accepted, LOCUSKIT_SPEC § S-3) throws, so nothing commits and
                // the pull counts a conflict. The stored tombstone HLC is read
                // again inside the transaction and the larger of it and the
                // delete's is written, so this arm never downgrades a tombstone
                // stamp, even one written since the gate read.
                try await storage.transaction(isolation: .serializable) { txn in
                    _ = try await txn.rowStore.deleteSync(table: record.table, where: predicate)
                    let storedTombstoneHLC = try await self.readFedTombstoneHLC(
                        rowStore: txn.rowStore, table: record.table, primaryKey: record.rowKey)
                    try await self.writeFedTombstoneHLC(
                        storage: txn, table: record.table,
                        primaryKey: record.rowKey, hlc: max(deleteHLC, storedTombstoneHLC ?? deleteHLC),
                        schemaVersion: record.schemaVersion, kitID: record.kitID)
                }
                _ = try? await PendingSkewQueue.deleteMatchingOlderThan(
                    tableName: record.table, rowKey: record.rowKey,
                    tombstoneHLC: record.hlc,
                    from: storage, sideTable: Self.fedPendingSkewTable)
                try await purgeParkedCloudKitOutbox(
                    for: record, storage: storage, generation: generation,
                    olderThan: isBelowStoredTombstone ? deleteHLC : nil)

            case .fieldLevelLWW:
                // Tombstone interplay (edit-beats-delete): tombstone wins only when
                // its HLC is >= ALL local per-column HLCs. A read error is a
                // `transportFailure` (`InboundApplyRead`), never a refusal.
                let localColumnHLCs = try await InboundApplyRead.run(table: Self.fedSyncMetaColsTable) {
                    try await ColumnHLCStore.readAll(
                        from: storage, sideTable: Self.fedSyncMetaColsTable,
                        tableName: record.table, primaryKey: record.rowKey)
                }
                let tombstoneHLC = record.hlc  // PackedHLC
                if !FieldLWWMerge.tombstoneWins(
                    tombstoneHLC: tombstoneHLC, localColumnHLCs: localColumnHLCs) {
                    return // edit-beats-delete: a local column was written later
                }
                // Delete, column-HLC clear and tombstone HLC commit as one
                // transaction, so a crash cannot leave stale column HLCs or a
                // missing tombstone HLC behind. A refused delete (LocusKit's S-3
                // seam) throws and nothing commits. The column-HLC clear is
                // best-effort: where its failure leaves the transaction open
                // (SQLite after an ordinary error, InMemory) it is tolerated;
                // where it ends the transaction (PostgreSQL always, SQLite after
                // a full disk or I/O error) the next write and the COMMIT fail
                // with `transactionEnded` (PERSISTENCEKIT_SPEC B-2c).
                try await storage.transaction(isolation: .serializable) { txn in
                    _ = try await txn.rowStore.deleteSync(table: record.table, where: predicate)
                    try? await ColumnHLCStore.clearAll(
                        from: txn, sideTable: Self.fedSyncMetaColsTable,
                        tableName: record.table, primaryKey: record.rowKey)
                    try await self.writeFedTombstoneHLC(
                        storage: txn, table: record.table,
                        primaryKey: record.rowKey, hlc: record.hlc.asHLC,
                        schemaVersion: record.schemaVersion, kitID: record.kitID)
                }
                // The skew purge, then the row's whole parked purge
                // (`purgeParkedCloudKitOutbox`), with no HLC bound.
                _ = try? await PendingSkewQueue.deleteMatchingOlderThan(
                    tableName: record.table, rowKey: record.rowKey,
                    tombstoneHLC: tombstoneHLC,
                    from: storage, sideTable: Self.fedPendingSkewTable)
                try await purgeParkedCloudKitOutbox(for: record, storage: storage, generation: generation)
            }
            return
        }

        // Inbound projection: a peer on another manifest version may send
        // columns this manifest excludes; writing them would overwrite local
        // derived values with stale remote copies.
        let rawInboundValues = record.values?.asTypedValues ?? [:]
        var projectedValues: [String: TypedValue]
        if !syncedTable.excludedColumns.isEmpty {
            let droppedKeys = rawInboundValues.keys.filter { syncedTable.excludedColumns.contains($0) }
            if !droppedKeys.isEmpty {
                let keyList = droppedKeys.sorted().joined(separator: ", ")
                logger.warning("inbound projection: dropping \(droppedKeys.count) excluded column(s) for table '\(syncedTable.name)': \(keyList)")
            }
            projectedValues = Projection.outboundStrip(values: rawInboundValues, excluded: syncedTable.excludedColumns)
        } else {
            projectedValues = rawInboundValues
        }
        let primaryKey = try SyncRowIdentity.primaryKey(
            projectedValues[syncedTable.primaryKeyColumn], rowKey: record.rowKey)
        projectedValues[syncedTable.primaryKeyColumn] = primaryKey
        let values = projectedValues

        switch syncedTable.conflictPolicy {
        case .appendOnly:
            // Insert-if-absent (SPEC B-4, Playground Rule 2): a row once
            // written is never changed by a remote record. A non-tombstone
            // record for a row this estate holds writes nothing and returns
            // normally, whether its values match the held row or not.
            if syncedTable.allowsTombstones {
                // A record at or below the recorded tombstone HLC does not
                // resurrect the deleted row.
                let localHLC = try await readFedSyncHLC(storage: storage, table: record.table, primaryKey: record.rowKey)
                if let localHLC, record.hlc.asHLC <= localHLC { return }
            }
            // The existence read fails as a `transportFailure`
            // (`InboundApplyRead`), never as a refusal, so it is never read
            // as "no row".
            let existing = try await InboundApplyRead.run(table: record.table) {
                try await storage.rowStore.query(table: record.table,
                    where: SyncRowIdentity.predicate(table: record.table, column: syncedTable.primaryKeyColumn, rowKey: record.rowKey, primaryKey: primaryKey),
                    orderBy: [], limit: 1, offset: nil)
            }
            if !existing.isEmpty { return }
            // A plain insert, never an upsert. With tombstones it commits with
            // its sync-HLC stamp in one transaction, so a later record for this
            // row in the same pull gates on it. A local insert of the same key
            // landing between the existence read and this write fails it with
            // `duplicateKey` (rethrown after rollback; the stamp is never
            // reached), which pull() counts as one conflict, and the local row
            // is not overwritten.
            if syncedTable.allowsTombstones {
                try await storage.transaction(isolation: .serializable) { txn in
                    _ = try await txn.rowStore.insertSync(table: record.table, values: values)
                    try await self.writeFedSyncHLC(
                        storage: txn, table: record.table,
                        primaryKey: record.rowKey, hlc: record.hlc.asHLC,
                        schemaVersion: record.schemaVersion, kitID: record.kitID)
                }
            } else {
                _ = try await storage.rowStore.insertSync(table: record.table, values: values)
            }

        case .lastWriterWinsByHLC:
            // The side-table HLC outlives a delete, so a stale re-insert is gated too.
            let localHLC = try await readFedSyncHLC(
                storage: storage, table: record.table, primaryKey: record.rowKey)
            if let localHLC, record.hlc.asHLC < localHLC {
                return // local is newer (or tombstone is newer) — skip remote
            }
            // Upsert and side-table HLC commit as one transaction, so a crash
            // cannot leave a new value with a stale HLC that a later stale edit
            // would overwrite. The HLC lives in `_fed_sync_meta`, not the row.
            try await storage.transaction(isolation: .serializable) { txn in
                _ = try await txn.rowStore.upsertSync(
                    table: record.table,
                    values: values,
                    conflictColumns: [syncedTable.primaryKeyColumn]
                )
                try await self.writeFedSyncHLC(
                    storage: txn, table: record.table,
                    primaryKey: record.rowKey, hlc: record.hlc.asHLC,
                    schemaVersion: record.schemaVersion, kitID: record.kitID)
            }

        case .remoteWins:
            _ = try await storage.rowStore.upsertSync(
                table: record.table,
                values: values,
                conflictColumns: [syncedTable.primaryKeyColumn]
            )

        case .localWins:
            // Insert only when no local row exists. An error from the count,
            // a refusal included, throws out of applyInbound as a
            // `transportFailure` (`InboundApplyRead`), so it is never read as
            // "no row": pull() logs it as "apply refused" and counts a
            // conflict, and skew replay keeps the held record queued.
            let existing = try await InboundApplyRead.run(table: record.table) {
                try await storage.rowStore.count(
                    table: record.table,
                    where: SyncRowIdentity.predicate(table: record.table, column: syncedTable.primaryKeyColumn, rowKey: record.rowKey, primaryKey: primaryKey)
                )
            }
            if existing == 0 {
                _ = try await storage.rowStore.insertSync(table: record.table, values: values)
            }

        case .fieldLevelLWW:
            // Reject an edit older than a recorded tombstone (see
            // readFedTombstoneHLC). Strict `<`, as in the LWW gates above.
            if let tombstoneHLC = try await readFedTombstoneHLC(
                storage: storage, table: record.table, primaryKey: record.rowKey),
               record.hlc.asHLC < tombstoneHLC {
                return // stale-before-tombstone edit — row stays deleted, no resurrection
            }

            // Row-grain HLC for the stale-resurrect guard, read before the
            // transaction (it does not depend on the transaction's writes).
            let existingRowHLC = try await readFedSyncHLC(
                storage: storage, table: record.table, primaryKey: record.rowKey)
            let rowHLCIsNewer = existingRowHLC == nil || record.hlc.asHLC > (existingRowHLC ?? record.hlc.asHLC)

            // Row existence, merge and writes share one transaction. An absent
            // row must receive the whole body even if stale column stamps remain.
            try await storage.transaction(isolation: .serializable) { txn in
                let heldRows = try await InboundApplyRead.run(table: record.table) {
                    try await txn.rowStore.query(table: record.table,
                        where: SyncRowIdentity.predicate(table: record.table,
                            column: syncedTable.primaryKeyColumn, rowKey: record.rowKey,
                            primaryKey: primaryKey),
                        orderBy: [], limit: 1, offset: nil)
                }
                let localColumnHLCs = if heldRows.isEmpty {
                    ColumnHLCMap()
                } else {
                    try await InboundApplyRead.run(table: Self.fedSyncMetaColsTable) {
                        try await ColumnHLCStore.readAll(
                            from: txn, sideTable: Self.fedSyncMetaColsTable,
                            tableName: record.table, primaryKey: record.rowKey)
                    }
                }
                let (columnsToApply, updatedColumnHLCs) = FieldLWWMerge.merge(
                    incomingValues: values,
                    incomingColumnHLCs: record.columnHLCs,
                    incomingRowHLC: record.hlc,
                    localColumnHLCs: localColumnHLCs
                )
                if !columnsToApply.isEmpty {
                    if heldRows.isEmpty {
                        // Required cleanup: leftover stamps cannot belong to the recreated row.
                        try await ColumnHLCStore.clearAll(
                            from: txn, sideTable: Self.fedSyncMetaColsTable,
                            tableName: record.table, primaryKey: record.rowKey)
                    }
                    // SQLite checks NOT NULL columns before resolving an upsert conflict.
                    // Carry the held row forward, overlaying only the winning columns.
                    var upsertValues = heldRows.first?.values ?? [:]
                    upsertValues.merge(columnsToApply) { _, incoming in incoming }
                    upsertValues[syncedTable.primaryKeyColumn] = primaryKey
                    _ = try await txn.rowStore.upsertSync(
                        table: record.table,
                        values: upsertValues,
                        conflictColumns: [syncedTable.primaryKeyColumn]
                    )
                }

                if !updatedColumnHLCs.isEmpty {
                    try await ColumnHLCStore.writeAll(
                        map: updatedColumnHLCs,
                        to: txn, sideTable: Self.fedSyncMetaColsTable,
                        tableName: record.table, primaryKey: record.rowKey)
                }

                if rowHLCIsNewer {
                    try await self.writeFedSyncHLC(
                        storage: txn, table: record.table,
                        primaryKey: record.rowKey, hlc: record.hlc.asHLC,
                        schemaVersion: record.schemaVersion, kitID: record.kitID)
                }
            }
        }
    }
}
