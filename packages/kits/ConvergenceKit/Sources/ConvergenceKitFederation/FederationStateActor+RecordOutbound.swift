// FederationStateActor+RecordOutbound.swift
//
// FederationStateActor's outbound observer sink.
// Over 150 lines: recordOutbound is one method of about 150 lines, and
// splitting a method body is a logic change, not a file split.

import Foundation
import MootProductIdentity
import ConvergenceKit
import PersistenceKit
import SubstrateTypes
import os

private let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "ConvergenceKitFederation.Engine")

extension FederationStateActor {
    func recordOutbound(_ change: TableChange) async {
        // Echo suppression (I-10): a `.syncApply` change came from
        // applyInbound (the RowStore sync-tagged writes); re-sending it would
        // ping-pong between peers forever. Outbox entries reloaded after a
        // restart passed this guard before they were stored.
        guard change.origin != .syncApply else { return }
        guard let manifest, let storage = self.storage else { return }
        // A denial retracts an earlier export (an update becomes a delete for
        // every peer). An authorizer error is not a denial: the change is
        // withheld and logged, never retracted, so a transient failure cannot
        // delete a row on other devices.
        let observedTable = change.table
        let decision = await manifest.outboundDecision(for: change)
        let change: TableChange
        switch decision {
        case .send(let authorized):
            change = authorized
        case .withhold:
            return
        case .withholdAfterError(let error):
            logger.error("federation: outbound authorizer failed for \(observedTable, privacy: .public); the change is withheld, not retracted: \(error, privacy: .public)")
            return
        }
        guard let syncedTable = manifest.table(named: change.table) else { return }
        guard syncedTable.direction != .pullOnly else { return }
        guard let rowKey = change.rowKey else { return }

        // Column projection: excluded columns are recomputed on every device,
        // so syncing them makes traffic proportional to local compute (a sync
        // storm). A delete carries no values; its tombstone still goes out.
        var effectiveChange = change
        let excluded = syncedTable.excludedColumns
        if !excluded.isEmpty, let rawValues = change.values {
            let stripped = Projection.outboundStrip(values: rawValues, excluded: excluded)
            if change.event == .update {
                // Storm kill: drop an update with no sync-meaningful column.
                // With `changedColumns`, every changed column must be excluded
                // (a score recompute whose snapshot still carries an unchanged
                // title). Without it, only the primary key may survive the strip.
                let pkColumn = syncedTable.primaryKeyColumn
                if let changedCols = change.changedColumns {
                    if changedCols.allSatisfy({ excluded.contains($0) }) {
                        return
                    }
                } else if Projection.isStormKill(stripped: stripped, primaryKeyColumn: pkColumn) {
                    return
                }
            }
            effectiveChange = TableChange(
                table: change.table,
                event: change.event,
                rowKey: change.rowKey,
                values: stripped,
                hlc: change.hlc,
                origin: change.origin,
                changedColumns: change.changedColumns
            )
        }

        // The SyncRecord is built at observe time, so the outbox holds
        // self-contained wire units and push only reads, batches, signs and
        // sends. The record carries no origin field; only non-`.syncApply`
        // changes reach this point. The change's own HLC is preferred;
        // otherwise one is minted. A refused mint (the last stamp has no
        // representable successor) is logged and the change is withheld, not
        // retracted: nothing is written, and this observer sink does not throw.
        let hlc: HLC
        if let supplied = effectiveChange.hlc {
            hlc = supplied
        } else {
            do {
                hlc = try hlcGenerator.send(now: nowMillis())
            } catch {
                logger.error("federation recordOutbound: HLC refused a stamp for \(observedTable, privacy: .public); the change is withheld, not retracted")
                return
            }
        }
        let eventKind = SyncEventKind(from: effectiveChange.event)
        // syncDeleted routes a delete to the receiver's tombstone path (LWW
        // gate and side-table HLC).
        let syncDeleted: Bool? = eventKind == .delete ? true : nil
        // fieldLevelLWW: stamp the written columns (every present column when
        // `changedColumns` is nil) with the capture HLC. The same map is also
        // written to the local `_fed_sync_meta_cols` below; without that local
        // baseline a later stale remote edit to a column this device wrote
        // would win (FieldLWWMerge treats a nil local column HLC as apply).
        let columnHLCs: ColumnHLCMap?
        if let raw = effectiveChange.values,
           syncedTable.conflictPolicy == .fieldLevelLWW,
           eventKind != .delete {
            let keysToStamp: [String]
            if let changedCols = effectiveChange.changedColumns {
                keysToStamp = raw.keys.filter { changedCols.contains($0) }
            } else {
                keysToStamp = Array(raw.keys)
            }
            columnHLCs = ColumnHLCMap.stampAll(keys: keysToStamp, hlc: PackedHLC(hlc))
        } else {
            columnHLCs = nil
        }
        let record = SyncRecord(
            table: effectiveChange.table,
            event: eventKind,
            rowKey: rowKey,
            values: effectiveChange.values.map { SyncValueMap($0) },
            hlc: PackedHLC(hlc),
            schemaVersion: manifest.schemaVersion,
            kitID: manifest.kitID,
            syncDeleted: syncDeleted,
            columnHLCs: columnHLCs
        )

        // FedOutboxStore.append coalesces by (table_name, row_key) and keeps
        // the newest HLC, which bounds hot-row growth.
        guard let payload = try? JSONEncoder().encode(record) else {
            logger.warning("federation recordOutbound: record encoding failed for \(record.table, privacy: .public); the change is withheld, not retracted")
            return
        }
        // Full-width HLC wire bytes; see the FedOutboxStore.swift header.
        let entry = FedOutboxEntry(
            id: UUID(),
            tableName: record.table,
            rowKey: rowKey.uuidString,
            hlcWireBytes: Data(hlc.wireBytes),
            payload: payload,
            enqueuedAt: iso8601Now()
        )
        do {
            try await storage.transaction(isolation: .serializable) { txn in
                // Check before metadata as well as append: a delayed scrub must
                // neither requeue the erased key nor advance its LWW baseline.
                guard try await !OutboundFenceStore.contains(
                    tableName: record.table, rowKey: rowKey.uuidString,
                    in: txn.rowStore, sideTable: FederationSyncEngine.outboundFenceTable
                ) else { return }
                if let columnHLCs, !columnHLCs.isEmpty {
                    try await ColumnHLCStore.writeAll(map: columnHLCs, to: txn,
                        sideTable: Self.fedSyncMetaColsTable, tableName: record.table, primaryKey: rowKey)
                }
                if record.event == .delete {
                    try await self.writeFedTombstoneHLC(storage: txn, table: record.table, primaryKey: rowKey,
                        hlc: hlc, schemaVersion: record.schemaVersion, kitID: record.kitID)
                } else {
                    try await self.writeFedSyncHLC(storage: txn, table: record.table, primaryKey: rowKey,
                        hlc: hlc, schemaVersion: record.schemaVersion, kitID: record.kitID)
                }
                try await FedOutboxStore.append(entry: entry, to: txn, table: Self.fedOutboxTable)
            }

        } catch {
            logger.warning("federation recordOutbound: outbox append failed for \(change.table)/\(rowKey): \(error)")
        }
    }
}
