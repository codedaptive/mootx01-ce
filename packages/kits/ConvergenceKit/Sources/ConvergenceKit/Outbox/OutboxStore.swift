// OutboxStore.swift
//
// Durable operations on the _ck_outbox side table.
//
// OutboxStore is transport-agnostic: it knows how to persist, coalesce, read,
// confirm, park, and retry outbox entries, but it does not know about CloudKit,
// CKRecord, or any other transport detail. The push cycle (PushCycle.swift in
// the CloudKit target) owns the transport seam.
//
// COALESCING RULE:
// Multiple changes to the same (table_name, row_key) collapse to the entry
// with the highest HLC. Rationale: the outbox is a queue of net
// changes, not a history. If a row is inserted and then updated before the
// next push, only the update needs to be sent — the insert is subsumed. If a
// row is inserted and then deleted, only the delete needs to be sent. The
// coalescing bounds hot-row growth in high-write workloads.
//
// PER-RECORD PUSH RESULTS:
// PushCycle consumes the per-record result dictionaries from
// modifyRecords(atomically:false) and classifies each result via CKErrorClass.classify.
// confirm(ids:from:) removes successfully pushed entries; park(id:from:) marks
// permanently-failed entries as is_parked=1 (excluded from readBatch);
// incrementRetryCount(id:from:) bumps retry_count on retryable failures.
// parkedEntries(from:) exposes parked entries for host-app diagnostics.
//
// PURGES:
// deleteMatchingParked removes parked entries a winning tombstone made moot;
// deleteMatchingOlderThan removes entries an inbound write has beaten;
// deleteEntries(tableName:rowKeys:in:) drops every entry, active or parked,
// for a set of row keys inside the caller's transaction (an erased source's
// queued payloads). SideTableRowKeyDrop (SideTableRowKeyDrop.swift) is
// the shared by-key drop that the two outboxes and the skew queue use.

import Foundation
import PersistenceKit
import SubstrateTypes

// MARK: - OutboxStore

/// Stateless namespace for durable outbox operations on PersistenceKit storage.
///
/// All functions are static; the storage instance, or the caller's open
/// transaction (`append(entry:to:)` transactional overload,
/// `deleteEntries(tableName:rowKeys:in:)`), is passed explicitly so the store
/// has no lifecycle coupling. Operations: append with coalescing, read,
/// confirm, park, retry, the purges (parked-after-tombstone, beaten-by-inbound,
/// drop-by-row-key), and re-mint. Callers are responsible for ensuring the
/// side schema exists (via `CKSideSchema.ensure(storage:)`) before calling any
/// of these functions.
public enum OutboxStore {

    package static let table = CKSideSchema.outboxTable

    // MARK: - Append with coalescing

    /// Append `entry` to the durable outbox, coalescing with any existing entry
    /// for the same `(tableName, rowKey)`. The storage overload opens a serializable
    /// transaction; a fenced key is skipped in that same append transaction.
    ///
    /// **Coalescing rule (newest-wins by HLC):** if the outbox already holds an
    /// entry for `(entry.tableName, entry.rowKey)` and that entry's HLC
    /// (decoded from `hlcWireBytes`) is strictly less than `entry`'s,
    /// the existing entry is deleted and `entry` is inserted in its place. If
    /// the existing entry's HLC is greater-or-equal (stale write — should not
    /// happen under normal operation, but guards against clock skew), the
    /// append is a no-op and the newer existing entry is preserved.
    ///
    /// The coalescing key is `(table_name, row_key)`, not the entry's UUID —
    /// each surviving entry carries a fresh UUID minted at its own append time.
    public static func append(entry: OutboxEntry, to storage: any Storage) async throws {
        try await storage.transaction(isolation: .serializable) { transaction in
            try await append(entry: entry, to: transaction)
        }
    }

    /// Transactional variant of `append(entry:to:)`.
    ///
    /// `CloudKitStateActor.recordOutbound`'s local-write path calls this overload
    /// inside an open `storage.transaction { txn in ... }` block. The outbox append
    /// then commits together with the local column-HLC write
    /// (`ColumnHLCStore.writeAll`) that runs beside it. Without that, a device's
    /// own local edit could reach the outbox, and from there the peers, with no
    /// truthful local `_ck_sync_meta_cols` baseline. A later stale remote edit could
    /// then overwrite it.
    public static func append(entry: OutboxEntry, to transaction: any StorageTransaction) async throws {
        guard try await !OutboundFenceStore.contains(
            tableName: entry.tableName, rowKey: entry.rowKey,
            in: transaction.rowStore, sideTable: CKSideSchema.outboundFenceTable
        ) else { return }
        try await append(entry: entry, to: transaction.rowStore)
    }

    // MARK: - Re-mint on re-enrollment

    /// Re-mint the HLC of every eligible pending outbox entry under the claimed nodeID.
    ///
    /// Called by `CloudKitStateActor` when re-enrolling after `reenrollRequired`
    /// from `EpochFence.heartbeat` at push time, or when `enable()` discovers a
    /// different claimed slot or a higher epoch, including on the same slot.
    ///
    /// WHY RE-MINT:
    /// Re-enrollment gives pending row HLCs the newly claimed node identity.
    /// A queued entry may already have reached a peer if confirmation failed;
    /// re-minting neither recalls that delivery nor guarantees a newer HLC than
    /// every prior delivery. This function mints from the supplied node ID and
    /// time without loading previously confirmed HLCs.
    ///
    /// Entries are processed in ascending HLC order (readBatch default) so the
    /// generator mints strictly increasing HLCs, preserving relative ordering
    /// among the re-minted entries. Each replacement checks the fence in its own
    /// serializable transaction, deleting but never reinserting a fenced snapshot entry.
    ///
    /// When the generator refuses a stamp this throws
    /// `SyncError.hlcCounterExhausted`. Entries already re-minted stay
    /// re-minted and later entries are untouched, because each entry has its
    /// own transaction. The caller does not persist the new identity, so the
    /// next enable detects the supersession again.
    ///
    /// Runs `remintAll(from:generator:nowMillis:)` (OutboxStore+Remint.swift)
    /// with a fresh generator for `newNodeID`.
    ///
    /// - Parameters:
    ///   - storage: The PersistenceKit storage instance.
    ///   - newNodeID: The claimed HLC node ID (1–15), which may be unchanged.
    ///   - nowMillis: Current wall-clock in milliseconds for the HLC generator seed.
    public static func remintAll(
        from storage: any Storage,
        newNodeID: Int32,
        nowMillis: Int64
    ) async throws {
        try await remintAll(from: storage, generator: HLCGenerator(nodeID: newNodeID), nowMillis: nowMillis)
    }
}
