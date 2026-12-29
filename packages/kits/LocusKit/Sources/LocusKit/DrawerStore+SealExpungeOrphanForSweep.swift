// DrawerStore+SealExpungeOrphanForSweep.swift
//
// `sealExpungeOrphanForSweep`: the sweep's orphan seal.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Seal a synthetic "expungeOrphan" audit event for a crash-window row.
    ///
    /// Called by the GLK integrity sweep after re-attempting the cross-kit
    /// delete. Unlike `sealExpungeOrphanAudit`, this path constructs the audit
    /// event from the current drawer state rather than from the original gate
    /// event (which was lost in the crash). The result is honest: the bitmaps
    /// reflect the post-tombstone state, and the "expungeOrphan" verb signals
    /// that the row was cleaned up by the sweep, not the live expunge path.
    ///
    /// The sweep cannot reconstruct the exact HLC that the original expunge
    /// used, so the event gets a fresh HLC stamp (sorted after all prior events
    /// for this row, per the monotonic HLC guarantee).
    ///
    /// Deterministic: the caller threads `now`; never calls Date() here.
    ///
    /// - Parameters:
    ///   - drawerId: the stable row id.
    ///   - changedBy: identity string for the actor (estate owner or "estate").
    ///   - now: the sweep's wall-clock snapshot in millis since UNIX epoch.
    ///
    /// - Throws: `LocusKitError.drawerNotFound` when the row is absent.
    ///   `LocusKitError` variants for storage or audit-log write failures.
    public func sealExpungeOrphanForSweep(
        drawerId: String,
        changedBy: String,
        now: Int64
    ) async throws {
        try Self.validateNonEmpty(drawerId, label: "drawerId")
        try Self.validateNonEmpty(changedBy, label: "changedBy")

        let rowUuid = try Self.requireUuid(drawerId, label: "drawerId")
        let estate = estateUuid
        let stamp = try hlc.stamp(now: now)

        // Read the current row to obtain bitmaps and lattice anchor. The row
        // is tombstoned (content zeroed), so these reflect the post-tombstone
        // state — correct for the "after" snapshot. The one read and the
        // append share one serializable transaction (LOCUSKIT_SPEC § 5 B-8a),
        // so the event records the bitmaps the row held when it was sealed.
        try await storage.transaction(isolation: .serializable) { txn in
            let row = try await LocusID.preferredRow(table: "drawers", id: drawerId, rows: txn.rowStore)
            guard let row else {
                throw LocusKitError.drawerNotFound(id: drawerId)
            }
            let adjBitmap = Self.int64(row["adjectiveBitmap"])
            let opBitmap  = Self.int64(row["operationalBitmap"])
            let provBitmap = Self.int64(row["provenance"])
            let latticeAnchor = SubstrateTypes.LatticeAnchor.udc(Self.string(row["udcCode"]))

            // Construct the synthetic orphan event from current drawer state.
            // `beforeBitmaps: nil` — the pre-tombstone snapshot is unavailable
            // (crash window; no original gate event). This is distinct from the
            // live expunge path where `beforeBitmaps` comes from the gate event.
            // Consumers that need to distinguish sweep-sealed from live-sealed
            // events can check for `beforeBitmaps == nil`.
            let orphanEvent = AuditEvent(
                estateUuid: estate,
                rowId: rowUuid,
                hlc: stamp,
                verb: "expungeOrphan",
                beforeBitmaps: nil,
                afterBitmaps: (adjective: adjBitmap, operational: opBitmap, provenance: provBitmap),
                beforeLatticeAnchor: nil,
                afterLatticeAnchor: latticeAnchor,
                actor: changedBy
            )
            try await txn.auditLog.append(orphanEvent)
        }
    }
}
