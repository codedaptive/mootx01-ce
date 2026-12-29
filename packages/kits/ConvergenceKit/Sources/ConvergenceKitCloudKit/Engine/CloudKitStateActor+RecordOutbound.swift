// CloudKitStateActor+RecordOutbound.swift
//
// `recordOutbound(_:)`: the storage observer's sink, which durably appends a
// local change to the _ck_outbox side table.
// Over 150 lines: one function, `recordOutbound`, kept whole (a conversion makes no logic edit).

import Foundation
import MootProductIdentity
import CloudKit
import ConvergenceKit
import PersistenceKit
import SubstrateTypes
import os

private let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "ConvergenceKitCloudKit.Engine")

extension CloudKitStateActor {
    /// Durably append an outbound change to the _ck_outbox side table.
    ///
    /// There is no in-memory fast path: the durable store IS the queue. A change
    /// is not considered captured until it is written to the outbox. Process death
    /// before this write loses the change, and that loss is accepted. enable() does
    /// not re-capture it: the observer fires only on a later write to the row, so
    /// the change is sent once that row changes again. Process death AFTER this
    /// write and BEFORE push confirmation is safe — the entry survives in the outbox.
    ///
    /// HLC is minted here (before append) so the outbox stores the ordered HLC
    /// at capture time. The push path uses this stored HLC for the CKRecord, not
    /// a fresh mint — ensuring that the logical ordering established at observe
    /// time is preserved all the way to the wire. A change that carries its own
    /// HLC keeps it. When the generator refuses a stamp (its last stamp has no
    /// representable successor), the refusal is logged with the table name and
    /// the change is withheld, not retracted: nothing is written, and the method
    /// returns without throwing because it is the storage observer's sink. A change
    /// with no row key, or for a table the manifest does not sync, is dropped. The
    /// append runs in the fenced transaction, so a fenced key is never queued.
    func recordOutbound(_ change: TableChange) async {
        // Echo suppression (I-10): discard changes that
        // originated from applyInbound. Without this guard, every inbound
        // sync write fires the storage observer, re-enters the outbox,
        // and is pushed back to the sending device — two live machines
        // ping-pong forever. The .syncApply origin is stamped by the
        // RowStore sync-tagged write paths (upsertSync / insertSync / deleteSync).
        guard change.origin != .syncApply else { return }
        guard let storage, let exportManifest = manifest else { return }
        guard let change = try? await exportManifest.authorizeOutboundChange(change) else { return }
        // From here on the manifest-derived values and storage come from the bound
        // `exportManifest`, `syncedTable` and `storage`, never the actor's `manifest`
        // or `storage`, which disable() may clear during the await above.
        // A change with no row key, or for a table the manifest does not sync,
        // is dropped before anything is minted or written.
        guard let rowKey = change.rowKey,
              let syncedTable = exportManifest.table(named: change.table) else { return }

        // Column projection: strip excluded columns
        // before building the outbox entry. Excluded columns are locally
        // recomputed on every device (scores, caches, derived values); syncing
        // them creates outbound traffic proportional to local compute — a sync
        // storm. Killing the entry here, before OutboxStore.append, ensures
        // zero database writes for derived-column recomputes.
        //
        // Deletes are unaffected: a delete carries no column values to strip,
        // and the tombstone must still propagate so remote replicas GC the row.
        let excluded = syncedTable.excludedColumns
        let effectiveValues: [String: TypedValue]?
        if !excluded.isEmpty, let rawValues = change.values {
            let stripped = Projection.outboundStrip(values: rawValues, excluded: excluded)
            if change.event == .update {
                // Storm kill: no sync-meaningful columns survived exclusion.
                //
                // Precision path: when changedColumns
                // is present, check whether every column that was ACTUALLY written in
                // this event is excluded. This catches mixed-column writes (e.g. a score
                // recompute that carries title in the merged row snapshot but did not
                // actually change it). Without this check, `isStormKill` would see title
                // in `stripped` and let the entry through even though the write was
                // entirely in excluded columns.
                //
                // Classic fallback (changedColumns nil = unknown/all): check whether only
                // the primary key survived the strip.
                if let changedCols = change.changedColumns {
                    if changedCols.allSatisfy({ excluded.contains($0) }) {
                        return
                    }
                } else if Projection.isStormKill(stripped: stripped, primaryKeyColumn: syncedTable.primaryKeyColumn) {
                    return
                }
            }
            effectiveValues = stripped
        } else {
            effectiveValues = change.values
        }

        // Mint HLC if the observation did not carry one (the InMemory and
        // SQLite observers do not stamp HLCs on TableChange notifications).
        // A refused mint writes nothing: no outbox entry, no column HLCs.
        let hlc: HLC
        if let supplied = change.hlc {
            hlc = supplied
        } else {
            do {
                hlc = try hlcGenerator.send(now: nowMillis())
            } catch {
                logger.error("recordOutbound: HLC refused a stamp for \(change.table, privacy: .public); the change is withheld, not retracted")
                return
            }
        }
        // The full-width wire encoding, not the legacy packed `HLC.packed`, which
        // truncates physical time to 40 bits (see OutboxEntry.swift).
        let hlcWireBytes = Data(hlc.wireBytes)

        // Encode values as a JSON SyncValueMap blob for transport-agnostic storage.
        // effectiveValues is the projection-stripped set; excluded columns
        // never reach the wire, so they are also never column-HLC-stamped below.
        let valuesData: Data?
        if let stripped = effectiveValues {
            valuesData = try? JSONEncoder().encode(SyncValueMap(stripped))
        } else {
            valuesData = nil
        }

        // For fieldLevelLWW tables, stamp columns with the capture HLC and encode
        // as a ColumnHLCMap blob.
        //
        // Precision path: when changedColumns is present, stamp ONLY the
        // columns that were actually written in this event (intersection of
        // changedColumns with the projection-stripped key set). Columns present in
        // the row snapshot but not written retain their existing remote HLC — they
        // are not displaced by a coarser "stamp all" that would falsely advance an
        // unchanged column's HLC and suppress a later legitimate write from a peer.
        //
        // Fallback (changedColumns nil = unknown/all): stamp all present columns.
        // Conservative: the receiver applies more columns than strictly necessary,
        // but this is safe.
        //
        // The actual map is kept in scope, not just its encoded Data. The same
        // local write's HLC goes to peers on the wire and is also stamped into the
        // local `_ck_sync_meta_cols` table (ColumnHLCStore.writeAll below). Without
        // that, ApplyInbound's fieldLevelLWW gate has no local baseline for a column
        // this device just wrote, and a later stale remote edit for that column
        // would be applied (FieldLWWMerge treats a missing local HLC as applicable).
        let colMap: ColumnHLCMap?
        let columnHLCsData: Data?
        if let stripped = effectiveValues, syncedTable.conflictPolicy == .fieldLevelLWW {
            let keysToStamp: [String]
            if let changedCols = change.changedColumns {
                // Stamp only columns that were actually changed and survived projection.
                keysToStamp = stripped.keys.filter { changedCols.contains($0) }
            } else {
                // Unknown: stamp all projected columns (backward-compatible fallback).
                keysToStamp = Array(stripped.keys)
            }
            let map = ColumnHLCMap.stampAll(
                keys: keysToStamp,
                hlc: PackedHLC(hlc)
            )
            colMap = map
            columnHLCsData = try? JSONEncoder().encode(map)
        } else {
            colMap = nil
            columnHLCsData = nil
        }

        let enqueuedAt = ISO8601DateFormatter().string(from: Date())
        let entry = OutboxEntry(
            id: UUID(),
            tableName: change.table,
            rowKey: rowKey.uuidString,
            event: SyncEventKind(from: change.event),
            valuesData: valuesData,
            hlcWireBytes: hlcWireBytes,
            enqueuedAt: enqueuedAt,
            columnHLCsData: columnHLCsData
        )

        do {
            // The queued local edit must also be the LWW baseline. Otherwise a
            // repeated remote row can undo a local edit before the next push.
            let localHLC = exportManifest.hlcWireRepresentation == .legacyPacked ? HLC(packed: hlc.packed) : hlc
            try await storage.transaction(isolation: .serializable) { txn in
                // Check before metadata as well as append: a delayed scrub must
                // neither requeue the erased key nor advance its LWW baseline.
                guard try await !OutboundFenceStore.contains(
                    tableName: change.table, rowKey: rowKey.uuidString,
                    in: txn.rowStore, sideTable: CKSideSchema.outboundFenceTable
                ) else { return }
                if let colMap, !colMap.isEmpty {
                    try await ColumnHLCStore.writeAll(map: colMap, to: txn,
                        sideTable: CKSideSchema.syncMetaColsTable,
                        tableName: change.table, primaryKey: rowKey)
                }
                if change.event == .delete {
                    try await self.writeTombstoneHLC(storage: txn, table: change.table,
                        primaryKey: rowKey, hlc: localHLC,
                        schemaVersion: exportManifest.schemaVersion, kitID: exportManifest.kitID)
                } else {
                    try await self.writeSyncHLC(storage: txn, table: change.table,
                        primaryKey: rowKey, pkColumn: syncedTable.primaryKeyColumn, hlc: localHLC,
                        schemaVersion: exportManifest.schemaVersion, kitID: exportManifest.kitID)
                }
                try await OutboxStore.append(entry: entry, to: txn)
            }
            // Arm after capture succeeds, including a fenced or coalesced no-op (B-11).
            // The debouncer coalesces rapid writes into one push cycle, preventing
            // per-keystroke push storms. arm() is a no-op when drainDebouncer is nil
            // (before enable(), after disable()). An arm during disable() is cancelled
            // with the debouncer.
            await drainDebouncer?.arm()
        } catch {
            logger.error("outbox append failed for \(change.table): \(String(describing: error))")
        }
    }
}
