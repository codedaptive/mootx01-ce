// CloudKitStateActor+ApplyLWWInboundDelete.swift
//
// The `.lastWriterWinsByHLC` tombstone arm of `applyInbound` (ApplyInbound.swift):
// an incoming delete decided against the row's stored `_ck_sync_meta` stamp.

import Foundation
import ConvergenceKit
import PersistenceKit
import SubstrateTypes

extension CloudKitStateActor {

    /// Apply or drop an incoming `.lastWriterWinsByHLC` delete (also appendOnly
    /// with tombstones) against the row's stored stamp.
    func applyLWWInboundDelete(
        _ decoded: DecodedRecord, syncedTable: SyncedTable, storage: any Storage
    ) async throws {
        // LWW gate: a delete below a stored live stamp is stale and dropped, with
        // no writes, so it cannot remove a newer local row. A delete below a
        // stored tombstone stamp (`is_deleted = 1`) applies: the stamp records a
        // local delete, not that the row is gone. It hard-deletes the row and
        // keeps the larger tombstone HLC. No stamp, or a delete at or above it,
        // applies as well.
        //
        // The stamp and `is_deleted` are read inside the transaction, never from
        // `preloadedSyncHLCs`: the map has no `is_deleted` and was read before the
        // batch, so a stamp an earlier record in the same batch changed is seen.
        // "Never downgrade" (keep the larger tombstone HLC) holds in this arm only;
        // `writeTombstoneHLC` stays an unconditional upsert, shared with
        // `recordOutbound` and the `.fieldLevelLWW` arm.
        //
        // Accepted residual: a stored tombstone stamp over a live row whose newer
        // local write bypassed the observer (HLC refused and withheld, a write
        // while disabled, a fence) loses to an older incoming delete, as in
        // Federation.
        let deleteHLC = decoded.hlc
        let predicate = SyncRowIdentity.predicate(table: decoded.table, column: syncedTable.primaryKeyColumn, rowKey: decoded.rowKey)
        // The hard-delete, tombstone-HLC write and required outbox purge
        // commit together. Otherwise a crash could leave a deleted row
        // without its stale-resurrect guard or with stale outbound payloads.
        //
        // A failed or refused delete throws out of the block, so nothing in it
        // commits. The tombstone HLC is written only for a delete that applied, and
        // the pull loop counts the record as a conflict. The refusal that matters is
        // LocusKit's S-3 seam: a peer's erase of a drawer this device holds as ever
        // accepted (LOCUSKIT_SPEC § S-3).
        //
        // The block returns nil for a dropped delete, else whether the delete
        // applied below the stored tombstone stamp.
        let isBelowStoredTombstone: Bool? = try await storage.transaction(isolation: .serializable) { txn in
            let storedTombstoneHLC = try await self.readTombstoneHLC(
                storage: txn, table: decoded.table, primaryKey: decoded.rowKey)
            if storedTombstoneHLC == nil,
               let storedLiveHLC = try await self.readSyncHLC(
                   storage: txn, table: decoded.table, primaryKey: decoded.rowKey,
                   pkColumn: syncedTable.primaryKeyColumn),
               deleteHLC < storedLiveHLC {
                return nil // stale delete: the local live row is newer
            }
            _ = try await txn.rowStore.deleteSync(table: decoded.table, where: predicate)
            // Persist the tombstone HLC after the hard-delete, so later stale inserts
            // for this (table, rowKey) are still gated.
            try await self.writeTombstoneHLC(
                storage: txn, table: decoded.table,
                primaryKey: decoded.rowKey,
                hlc: max(deleteHLC, storedTombstoneHLC ?? deleteHLC),
                schemaVersion: decoded.syncMeta.schemaVersion,
                kitID: decoded.syncMeta.kitID)
            try await self.purgeSupersededOutboxEntries(decoded, in: txn)
            return storedTombstoneHLC.map { deleteHLC < $0 } ?? false
        }
        guard let isBelowStoredTombstone else { return }
        // Purge the skew-queue and parked-outbox payloads for this row. The tombstone
        // has won the LWW gate, so pending-skew entries older than it are already
        // superseded. Parked outbox entries for this row would never be pushed
        // (is_parked = 1), so keeping them is open-ended payload retention. A delete
        // that applied below the stored tombstone stamp purges only parked entries
        // strictly older than its HLC, so a parked local write newer than the
        // delete survives. These purges stay outside the transaction: they are
        // best-effort (`try?`) storage reclaim, not part of the value and HLC
        // correctness gate.
        _ = try? await PendingSkewQueue.deleteMatchingOlderThan(
            tableName: decoded.table, rowKey: decoded.rowKey,
            tombstoneHLC: PackedHLC(deleteHLC),
            from: storage, sideTable: CKSideSchema.pendingSkewTable)
        if isBelowStoredTombstone {
            _ = try? await OutboxStore.deleteMatchingParked(
                tableName: decoded.table, rowKey: decoded.rowKey.uuidString,
                olderThan: deleteHLC, from: storage)
        } else {
            _ = try? await OutboxStore.deleteMatchingParked(
                tableName: decoded.table, rowKey: decoded.rowKey.uuidString, from: storage)
        }
    }
}
