// FedOutboxStore.swift
//
// Durable outbox for the Federation sync backend (_fed_outbox side table).
//
// This file holds the FedOutboxStore namespace and its two public append
// overloads. FedOutboxEntry.swift holds the entry; FedOutboxStore+Coalesce,
// +Read and +Confirm hold the rest of the namespace.
//
// The Federation outbox stores post-encoded SyncRecord payloads rather than
// raw SyncValueMap blobs. At observe time (recordOutbound), the engine
// converts the TableChange to a SyncRecord immediately and persists the
// JSON-encoded result here. On push(), entries are read, decoded, and
// batched into a SignedEnvelope — the relay transport is the only consumer.
//
// PAYLOAD FORMAT:
// Each row holds the complete wire-ready SyncRecord JSON. The engine encodes
// at observe time (not at push time), so the push path is read, batch, sign,
// send. The record carries the values, the event kind and the column HLC map.
//
// COALESCING RULE:
// Multiple changes to the same (table_name, row_key) collapse to the entry
// with the highest HLC (decoded from `hlc_wire`). Newer-HLC write
// subsumes the older one, bounding hot-row growth in high-write workloads.
// When both payloads decode and carry column HLC maps, coalescing keeps
// the highest stamp per column so successive partial stamps survive in
// the newest record's full body. Otherwise its payload stays unchanged.
//
// Coalescing and ordering use `hlc_wire` (full-width `HLC.wireBytes`), not the
// dead 40-bit `packed_hlc`.
//
// CONFIRMATION SEMANTICS:
// relay.send is synchronous. confirm(ids:from:table:) clears the surviving
// entries only after every actual peer send succeeds. A failed send retains
// those entries for retry; fence purges are independent of confirmation.
//
// ECHO SUPPRESSION INVARIANT (I-10):
// Entries are written from recordOutbound, which already guards
// change.origin != .syncApply. Entries loaded from the durable outbox on
// restart are SyncRecords (post-encoding); they carry no origin field.
// They are by definition local writes — the echo-suppression guard fired
// at observe time and is not re-evaluated on reload. Durability does not
// break echo suppression.

import ConvergenceKit
import PersistenceKit

// MARK: - FedOutboxStore

/// Stateless namespace for durable outbox operations on the `_fed_outbox`
/// side table.
///
/// All functions are static; the storage instance (or the caller's open
/// transaction) and the table name are passed explicitly. The side-schema
/// must exist before calling any of these functions: the Federation engine's
/// `enable` declares it (through `FederationStateActor.ensureFedSyncMetaTable`).
///
/// The table name is a parameter, not hardcoded here. Callers outside this
/// module pass the public `FederationSyncEngine.outboxTable`; the engine
/// passes `FederationStateActor.fedOutboxTable`, which is defined from it.
public enum FedOutboxStore {

    // MARK: - Append with coalescing

    /// Append `entry` to the durable outbox table, coalescing with any
    /// existing entry for the same `(tableName, rowKey)`. The storage overload
    /// opens a serializable transaction; a fenced key is skipped in that same
    /// append transaction.
    ///
    /// **Coalescing rule (newest-wins by HLC):** if an entry already
    /// exists for `(entry.tableName, entry.rowKey)` and its decoded HLC
    /// (`hlc_wire`) is strictly less than `entry`'s, the existing
    /// entry is deleted and `entry` is inserted in its place. If the
    /// existing entry's HLC is greater-or-equal, the append is a no-op
    /// (stale write, preserves newer existing entry).
    ///
    /// When both payloads decode as SyncRecord and carry column HLC maps,
    /// the replacement keeps the highest stamp per column from both maps.
    /// Successive updates can stamp different columns even though each body
    /// is complete. Otherwise the incoming payload is kept unchanged.
    public static func append(
        entry: FedOutboxEntry,
        to storage: any Storage,
        table: String
    ) async throws {
        try await storage.transaction(isolation: .serializable) { transaction in
            try await append(entry: entry, to: transaction, table: table)
        }
    }

    /// Transactional variant of `append(entry:to:table:)`.
    ///
    /// `FederationStateActor.recordOutbound`'s local-write path calls this
    /// overload from inside an open `storage.transaction { txn in ... }` block,
    /// so the durable outbox append commits atomically with the local
    /// column-HLC bookkeeping write (`ColumnHLCStore.writeAll`). Without that
    /// baseline, a device's own local edit could ship to peers and then be
    /// clobbered by a later stale remote edit.
    public static func append(
        entry: FedOutboxEntry,
        to transaction: any StorageTransaction,
        table: String
    ) async throws {
        guard try await !OutboundFenceStore.contains(
            tableName: entry.tableName, rowKey: entry.rowKey,
            in: transaction.rowStore, sideTable: FederationSyncEngine.outboundFenceTable
        ) else { return }
        try await append(entry: entry, to: transaction.rowStore, table: table)
    }
}
