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
    /// Append an encode-completion audit marker for one encode drain unit.
    /// Called by the GLK drain worker's
    /// onEncoded hook; delegates to `DrawerStore.appendEncodeCompleteMarker`,
    /// which seals an informational audit event (verb `encodeComplete`,
    /// actor `encode_worker`, `reason: "session=<id> rows=<n>"`) with no
    /// bitmap change.
    func appendEncodeCompleteMarker(
        firstDrawerID: String,
        rowCount: Int,
        unitSessionID: String,
        at completedAt: Date
    ) async throws {
        try await store.appendEncodeCompleteMarker(
            drawerId: firstDrawerID,
            rowCount: rowCount,
            unitSessionID: unitSessionID,
            at: completedAt
        )
    }

    /// All audit events for one row, HLC-ascending. Public pass-through to
    /// `DrawerStore.auditEventsForRow` so audit consumers (the A2/A3 marker
    /// readers, the C3 timing derivation) read through the Estate seam
    /// rather than reaching into the store.
    func auditEventsForRow(_ rowID: UUID) async throws -> [AuditEvent] {
        try await store.auditEventsForRow(rowID)
    }

    /// Estate-wide audit page in HLC order, strictly after `after` (nil =
    /// from the beginning), capped at `limit`. The watermark-paging seam for
    /// the timing derivation.
    func auditEvents(after: HLC?, limit: Int) async throws -> [AuditEvent] {
        try await store.auditEvents(after: after, limit: limit)
    }

    /// Append a reindex-completion marker, the tier-3 boundary of a cycle.
    func appendReindexCompleteMarker(
        rowCount: Int,
        unitSessionID: String,
        at completedAt: Date
    ) async throws {
        try await store.appendReindexCompleteMarker(
            rowCount: rowCount, unitSessionID: unitSessionID, at: completedAt)
    }

    /// Append a dream-cycle bracket marker.
    /// A cycle emits `.start` when it begins and `.end` when it completes,
    /// both with the same session id, so CYCLE-dreamt time is attributable
    /// from the audit log alone.
    func appendDreamCycleMarker(
        phase: DrawerStore.DreamCyclePhase,
        unitSessionID: String,
        at markedAt: Date
    ) async throws {
        try await store.appendDreamCycleMarker(
            phase: phase,
            unitSessionID: unitSessionID,
            at: markedAt
        )
    }
}
