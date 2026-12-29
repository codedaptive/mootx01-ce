// LOCAL PRESERVATION (SensitivityFilteredRowStore.deleteSync):
// The retraction tombstone is self-delivered by the CloudKit pull path (every
// push is reflected back to the originating device via zone-change pull).
// Without a guard, applyInbound would call deleteSync here and hard-delete the
// local restricted row. The guard queries every row the tombstone matches before
// forwarding: if any is above-ceiling locally, the delete is blocked (returns 0). The local
// restricted copy is the authoritative version on this device; inbound tombstones
// for above-ceiling rows are either our own retraction (do not delete locally) or
// a peer deleting a stale below-ceiling snapshot (the peer's view was already
// retracted; local state wins).
//
// DEMOTION EDGE:
// If the row is later demoted below the ceiling, a local write that emits a
// below-ceiling UPDATE passes through the observer filter into the outbox;
// peers can then re-receive the row. The deleteSync guard checks
// the CURRENT sensitivity, so a below-ceiling row is forwarded normally.

import Foundation
import os
import MootProductIdentity
import PersistenceKit
import SubstrateTypes

extension SensitivityFilteredRowStore {
    // MARK: Sync-tagged write paths — inbound sensitivity gate

    /// Inbound sync insert gate.
    ///
    /// Throws SensitivityCeilingError when the row's adjectiveBitmap sensitivity
    /// exceeds the configured ceiling, and first a constraint violation when the
    /// row sends that column under another letter case or a type mismatch when
    /// it sends it as anything but an int or bitmap; then a constraint violation
    /// when the bitmap is one no row may hold (`refuseUnfileableAdjective`).
    /// PullCycle's per-record catch counts the throw as a conflict; the row is
    /// not written locally. An admitted row goes to the `InboundSyncStorage`
    /// row store, whose inbound rules may refuse it the same way.
    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try admit(table: table, values)
        return try await base.insertSync(table: table, values: values)
    }

    /// The ceiling's inbound refusals, in order, on every table: a letter-case
    /// key, an unreadable type, a sensitivity above the ceiling, then an
    /// unfileable bitmap.
    private func admit(table: String, _ values: [String: TypedValue]) throws {
        try refuseCaseVariantAdjective(values)
        try refuseUnreadableAdjective(values)
        let ceiling = ceilingGetter()
        if exceedsCeiling(values, ceiling: ceiling) {
            let raw = values["adjectiveBitmap"].flatMap { sensitivityRaw(from: $0) } ?? 0
            throw SensitivityCeilingError(table: table, sensitivityRaw: raw, ceilingRaw: ceiling.rawValue)
        }
        try refuseUnfileableAdjective(values)
    }

    /// Inbound sync upsert gate.
    ///
    /// Throws SensitivityCeilingError when the row's adjectiveBitmap sensitivity
    /// exceeds the configured ceiling, and first a constraint violation when the
    /// row sends that column under another letter case or a type mismatch when
    /// it sends it as anything but an int or bitmap; then a constraint violation
    /// when the bitmap is one no row may hold (`refuseUnfileableAdjective`).
    /// Integrity-hook repair writes use the non-sync `upsert`, which this gate
    /// does not see; the filtered observer judges their TableChange events too,
    /// so readable above-ceiling updates become content-free tombstones.
    /// An admitted row goes to the `InboundSyncStorage` row store, whose inbound
    /// rules may refuse it the same way.
    @discardableResult
    func upsertSync(table: String, values: [String: TypedValue],
                    conflictColumns: [String]) async throws -> RowHandle {
        try admit(table: table, values)
        return try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }

    /// Inbound sync delete (tombstone) — forwarded unless a row it matches is above-ceiling locally.
    ///
    /// Tombstone CKRecords carry only row identity (UUID + delete HLC), not content.
    /// Forwarding tombstone deletes normally preserves the deletion signal's propagation
    /// without leaking content.
    ///
    /// TIER-RISE SELF-DELIVERY GUARD:
    /// When SensitivityFilteredObserver emits a retraction tombstone for an above-ceiling
    /// UPDATE, that tombstone is pushed to CloudKit and then self-delivered to this device
    /// on the next pull cycle. Without this guard, applyInbound would hard-delete the local
    /// restricted row. The guard queries every row the tombstone matches: if any is
    /// above-ceiling locally, the tombstone is blocked (returns 0). The local
    /// restricted copy is the authoritative version; inbound tombstones for
    /// above-ceiling rows are either our own retraction
    /// (must not delete locally) or a peer deleting a stale below-ceiling snapshot
    /// (peer's view was already retracted; local state wins). Below-ceiling rows are
    /// forwarded unchanged — peer-delete semantics are preserved for visible rows,
    /// and the `InboundSyncStorage` row store the wrapper is built over applies
    /// its drawers rules to an
    /// admitted delete: it may refuse it, throwing (S-3, a drawer this device knows
    /// was ever accepted; R-7, a tombstoned row's id that cannot be ledgered or an
    /// estate with no readable `estate_uuid`), and it records each tombstoned row it
    /// deletes in `erasure_ledger` (LOCUSKIT_SPEC § R-7). A delete this guard blocks
    /// never reaches it, so it ledgers nothing.
    @discardableResult
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        let ceiling = ceilingGetter()
        // Pre-flight: check whether any row being deleted is above-ceiling locally.
        // Same predicate as the delete, every match read (no limit): the engine's
        // tombstone predicate names the UUID and both text spellings of it, so one
        // key can match two rows (one per letter case), and checking only the
        // first would let a below-ceiling twin carry the delete onto an
        // above-ceiling row.
        let existing = try await base.query(
            table: table,
            where: predicate,
            orderBy: [],
            limit: nil,
            offset: nil
        )
        if existing.contains(where: { exceedsCeiling($0.values, ceiling: ceiling) }) {
            // A matched row exists locally and is above the sensitivity ceiling.
            // Block the inbound tombstone — the local restricted copy must survive.
            // Caller-initiated deletes use delete() (not deleteSync()) so they are
            // not affected by this gate.
            //
            // Demotion edge (open): if the row's tier rises above ceiling (a
            // retraction tombstone ships), then falls back below ceiling, and the
            // tombstone self-delivers while the row is already demoted, the guard
            // FORWARDS the tombstone here (demotion means exceedsCeiling returns
            // false for the demoted row) and the local row is hard-deleted.
            // ConvergenceKit's HLC-based resurrection (the demotion UPDATE at a
            // higher HLC than the tombstone) is expected to restore the row on the
            // next push/pull cycle. This behavior is not specified in
            // CONVERGENCEKIT_SPEC: confirm it before the secret tier is cleared for
            // production.
            return 0
        }
        return try await base.deleteSync(table: table, where: predicate)
    }
}
