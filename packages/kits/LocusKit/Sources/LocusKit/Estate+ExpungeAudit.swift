import EngramLib
import Foundation
import IntellectusLib
import PersistenceKit
import SubstrateML
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

public extension Estate {
    /// Seal the success audit event for an expunge whose storage phase
    /// was run with `sealAudit: false`.
    ///
    /// GLK calls this after the cross-kit vector delete completes
    /// successfully. The `event` is the value returned by
    /// `expungeReturningUnsealedEvent(rowID:reason:confirmation:sensitivityCeiling:exportableOnly:now:)`.
    ///
    /// Deterministic: the event already carries the HLC stamped from the verb's
    /// `now`; nothing here reads `Date()`.
    func sealExpungeAudit(_ event: AuditEvent) async throws {
        try await store.sealExpungeAudit(event)
    }

    /// Seal a cross-kit-orphan audit event for an expunge whose storage
    /// phase succeeded but whose cross-kit vector delete (step 2) failed.
    ///
    /// GLK calls this on `crossKitVectorDeleteFailed` before rethrowing.
    /// The `event` is the value returned by
    /// `expungeReturningUnsealedEvent(rowID:reason:confirmation:sensitivityCeiling:exportableOnly:now:)`.
    /// The orphan event uses verb `"expungeOrphan"` so audit consumers
    /// can distinguish a clean expunge from a partial one by reading the
    /// substrate audit trail.
    ///
    /// Deterministic: the caller threads the same `now` the verb received.
    func sealExpungeOrphanAudit(
        rowID: RowID,
        successEvent: AuditEvent,
        now: Date
    ) async throws {
        let changedBy = (try? await store.readManifest().ownerIdentifier) ?? ""
        try await store.sealExpungeOrphanAudit(
            drawerId: rowID,
            successEvent: successEvent,
            changedBy: changedBy.isEmpty ? "estate" : changedBy,
            now: now
        )
    }

    /// Seal a synthetic "expungeOrphan" audit event for a crash-window row.
    ///
    /// Called by the GLK `runExpungeIntegritySweep` maintenance function after
    /// re-attempting the cross-kit vector delete. Unlike `sealExpungeOrphanAudit`,
    /// this path constructs the audit event from the current drawer state rather
    /// than from the original gate event (which was lost in the crash window).
    ///
    /// Deterministic: `now` is millis since UNIX epoch, threaded in by the
    /// sweep; never calls Date() here.
    func sealExpungeOrphanAuditSynthetic(rowID: RowID, now: Int64) async throws {
        let changedBy = (try? await store.readManifest().ownerIdentifier) ?? ""
        try await store.sealExpungeOrphanForSweep(
            drawerId: rowID,
            changedBy: changedBy.isEmpty ? "estate" : changedBy,
            now: now
        )
    }

    /// Query for tombstoned drawers that have no sealed "tombstone" or
    /// "expungeOrphan" audit event.
    ///
    /// Used by the GLK `runExpungeIntegritySweep` maintenance function to
    /// enumerate rows in the crash-window state (tombstoned storage, silent
    /// audit trail). The caller re-attempts the cross-kit delete and seals
    /// a synthetic orphan audit for each returned row.
    ///
    /// - Throws: `LocusKitError` when the underlying storage query fails.
    func tombstonedRowsWithoutExpungeAudit() async throws -> [Drawer] {
        try await store.tombstonedRowsWithoutExpungeAudit()
    }
}
