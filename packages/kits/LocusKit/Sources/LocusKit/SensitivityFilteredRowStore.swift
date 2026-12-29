// INBOUND: Wraps RowStore.insertSync() / upsertSync() (the paths applyInbound
// uses to write received rows). When an inbound record's adjectiveBitmap exceeds
// the ceiling, the wrapper throws SensitivityCeilingError. PullCycle's per-record
// catch counts the throw as a conflict and continues. The row is not written locally.
// Both gates read the adjectiveBitmap column of any table that carries one:
// drawers, tunnels, kg_facts, proposals, associations and learned_references;
// diary rows have none and pass. The inbound gate reads it by exact name, so it
// first refuses a row on any table that sends the column under another ASCII
// letter case (`refuseCaseVariantAdjective`): SQLite matches column names
// ignoring case and would store such a key under the real column past the
// ceiling (on proposals, associations and learned_references no later rule
// reads it). For the same reason it refuses
// an `adjectiveBitmap` sent as anything but an int or bitmap
// (`refuseUnreadableAdjective`): the ceiling cannot read it, and SQLite would
// store text or a real number as the integer it spells. After the ceiling it
// refuses, on every table, an `adjectiveBitmap` no row may hold
// (`refuseUnfileableAdjective`): a sensitivity off the four tiers, a trust
// above 6, or secret with public (I-22). The inbound seam refuses the same on
// drawers, kg_facts and tunnels; this covers proposals, associations and
// learned_references, which carry the same layout and no later rule reads
// (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver, The ceiling, both ports).
// The Rust twin refuses the same inbound rows in the
// same order and has the same `deleteSync` guard.
// The wrapper is built over an `InboundSyncStorage` (its own, or the one it is
// handed), so an admitted inbound row then meets LocusKit's inbound rules: the
// device-local operational bits (`InboundDeviceLocalBits`), the fact arrival
// rule and a peer's source re-grade (LOCUSKIT_SPEC § INBOUND_DEVICE_LOCAL_BITS,
// § FACT_SOURCE_REGRADE). The ceiling gate runs first; those rules run on the
// rows it admits, in the order `InboundSyncStorage` documents.

import Foundation
import os
import MootProductIdentity
import PersistenceKit
import SubstrateTypes

// MARK: - SensitivityFilteredRowStore

/// RowStore wrapper that intercepts the sync-tagged write paths (insertSync, upsertSync)
/// to enforce the sensitivity ceiling on inbound applies.
///
/// When ConvergenceKit's applyInbound calls insertSync/upsertSync on this wrapper and
/// the inbound record's adjectiveBitmap exceeds the ceiling, the wrapper throws
/// SensitivityCeilingError. PullCycle's per-record catch counts it as a conflict and
/// continues to the next record. The row is not written locally.
///
/// All non-sync write paths (insert, upsert, update, delete) are forwarded unchanged —
/// caller-initiated writes are sensitivity-gated at the LocusKit verb layer at capture
/// time, not here.
///
/// deleteSync is guarded: when the local row is above-ceiling, the inbound tombstone
/// is blocked (tier-rise self-delivery guard). When the row is at or below
/// ceiling, the tombstone is forwarded so peer-deletion signals propagate normally.
struct SensitivityFilteredRowStore: RowStore {
    /// The `InboundSyncStorage` row store (the storage's, or the
    /// transaction's): an admitted sync write meets the inbound rules there.
    let base: any RowStore
    /// Reads the parent's shared ceiling at call time.
    let ceilingGetter: @Sendable () -> AdjectiveSensitivity

    // MARK: Caller-initiated write paths (forwarded unchanged)

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await base.insert(table: table, values: values)
    }

    @discardableResult
    func upsert(table: String, values: [String: TypedValue],
                conflictColumns: [String]) async throws -> RowHandle {
        try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }

    @discardableResult
    func update(table: String, values: [String: TypedValue],
                where predicate: StoragePredicate) async throws -> Int {
        try await base.update(table: table, values: values, where: predicate)
    }

    @discardableResult
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await base.delete(table: table, where: predicate)
    }

    // MARK: Read paths (forwarded unchanged)

    func query(table: String, where predicate: StoragePredicate?,
               orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
        try await base.query(table: table, where: predicate,
                             orderBy: orderBy, limit: limit, offset: offset)
    }

    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await base.count(table: table, where: predicate)
    }

    func countGrouped(table: String, groupBy: GroupKey, where predicate: StoragePredicate?) async throws -> [RowGroupCount] {
        try await base.countGrouped(table: table, groupBy: groupBy, where: predicate)
    }

    func querySkipCorrupt(table: String, where predicate: StoragePredicate?,
                          orderBy: [OrderClause], limit: Int?, offset: Int?,
                          columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        try await base.querySkipCorrupt(table: table, where: predicate,
                                        orderBy: orderBy, limit: limit, offset: offset,
                                        columns: columns)
    }

    func query(table: String, where predicate: StoragePredicate?,
               orderBy: [OrderClause], limit: Int?, offset: Int?,
               columns: [String]?) async throws -> [StorageRow] {
        try await base.query(table: table, where: predicate,
                             orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
}
