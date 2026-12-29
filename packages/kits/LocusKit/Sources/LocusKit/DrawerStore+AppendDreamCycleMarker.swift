// DrawerStore+AppendDreamCycleMarker.swift
//
// `appendDreamCycleMarker`.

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
    /// Append a dream-cycle bracket marker (A3): an informational audit
    /// event anchored on the ESTATE itself (`rowId == estateUuid` — a dream
    /// cycle belongs to no single drawer), with zero bitmaps, the
    /// unclassified lattice anchor, actor `dreaming_daemon`, and
    /// `reason: "session=<id>"`. Same no-gate rationale as
    /// `appendEncodeCompleteMarker`: nothing mutates, the gate governs
    /// bitmap writes.
    public func appendDreamCycleMarker(
        phase: DreamCyclePhase,
        unitSessionID: String,
        at markedAt: Date
    ) async throws {
        try Self.validateNonEmpty(unitSessionID, label: "unitSessionID")
        let nowMillis = EpochMillis.from(markedAt)
        let stamp = try hlc.stamp(now: nowMillis)
        let estate = estateUuid
        let zero: (adjective: Int64, operational: Int64, provenance: Int64) = (0, 0, 0)
        let anchor = SubstrateTypes.LatticeAnchor.udc("000")
        let event = AuditEvent(
            estateUuid: estate,
            rowId: estate,
            hlc: stamp,
            verb: phase.rawValue,
            beforeBitmaps: zero,
            afterBitmaps: zero,
            beforeLatticeAnchor: anchor,
            afterLatticeAnchor: anchor,
            actor: "dreaming_daemon",
            reason: "session=\(unitSessionID)")
        try await sourceTransaction(isolation: .serializable, now: markedAt) { txn in
            try await txn.auditLog.append(event)
        }
    }
}
