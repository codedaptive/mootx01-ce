// DrawerStore+appendReindexCompleteMarker.swift
//
// `appendReindexCompleteMarker`: Append a reindex-completion marker (C3): an informational
// estate-anchored audit event sealing when a full-corpus basis retrain FINISHED — the CYCLE tier-3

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
    /// Append a reindex-completion marker (C3):
    /// an informational estate-anchored audit event sealing when a
    /// full-corpus basis retrain FINISHED — the CYCLE tier-3 boundary (a
    /// row's own novel vocabulary becomes semantically findable only after
    /// the first retrain that follows it). Verb `reindexComplete`, actor
    /// `reindex_worker`, reason `session=<id> rows=<n>`. Same no-gate,
    /// before==after shape as the other markers.
    public func appendReindexCompleteMarker(
        rowCount: Int,
        unitSessionID: String,
        at completedAt: Date
    ) async throws {
        try Self.validateNonEmpty(unitSessionID, label: "unitSessionID")
        let nowMillis = EpochMillis.from(completedAt)
        let stamp = try hlc.stamp(now: nowMillis)
        let estate = estateUuid
        let zero: (adjective: Int64, operational: Int64, provenance: Int64) = (0, 0, 0)
        let anchor = SubstrateTypes.LatticeAnchor.udc("000")
        let event = AuditEvent(
            estateUuid: estate,
            rowId: estate,
            hlc: stamp,
            verb: "reindexComplete",
            beforeBitmaps: zero,
            afterBitmaps: zero,
            beforeLatticeAnchor: anchor,
            afterLatticeAnchor: anchor,
            actor: "reindex_worker",
            reason: "session=\(unitSessionID) rows=\(rowCount)")
        try await sourceTransaction(isolation: .serializable, now: completedAt) { txn in
            try await txn.auditLog.append(event)
        }
    }
}
