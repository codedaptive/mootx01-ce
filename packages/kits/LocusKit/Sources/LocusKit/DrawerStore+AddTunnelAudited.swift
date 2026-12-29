// DrawerStore+AddTunnelAudited.swift
//
// `addTunnelAudited`: a tunnel add with its audit event.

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
    /// Insert a stamped tunnel and its capture event in one serializable
    /// source transaction (LOCUSKIT_SPEC I-8, § 5, Audited tunnel insert and unretire). Duplicate ids, a second
    /// parent, undeclared fields and illegal raws are invalid content. Row,
    /// audit and observer failures roll back together; telemetry follows commit.
    /// Returns the stored tunnel, including its endpoint sensitivity stamp.
    public func addTunnelAudited(_ tunnel: Tunnel, changedBy: String, now: Date) async throws -> Tunnel {
        try Self.validateNonEmpty(tunnel.id, label: "id")
        try Self.validateNonEmpty(changedBy, label: "changedBy")
        try Self.validateNonEmpty(tunnel.sourceWing, label: "sourceWing")
        try Self.validateNonEmpty(tunnel.sourceRoom, label: "sourceRoom")
        try Self.validateNonEmpty(tunnel.targetWing, label: "targetWing")
        try Self.validateNonEmpty(tunnel.targetRoom, label: "targetRoom")
        try Self.validateNonEmpty(tunnel.label, label: "label")
        try Self.validateNonEmpty(tunnel.addedBy, label: "addedBy")
        let vocab = try TunnelAuditVocabulary.frozen.mapError {
            LocusKitError.invalidContent("Tunnel vocabulary failed to freeze: \($0)")
        }.get()
        let stamp = try hlc.stamp(now: EpochMillis.from(now))
        let estate = estateUuid
        let stored = try await sourceTransaction(isolation: .serializable, now: now) { txn in
            let duplicates = try await LocusID.matchingRows(table: "tunnels", column: "id", id: tunnel.id, filter: [], rows: txn.rowStore)
            guard duplicates.isEmpty else {
                throw LocusKitError.invalidContent("Tunnel id already exists")
            }
            if tunnel.kind == .parent, let childID = tunnel.sourceDrawerId {
                // Keep the one-parent check under the same write lock as the
                // insert, including the other port's UUID spelling (LOCUSKIT_SPEC, ID binding).
                let parents = try await LocusID.matchingRows(table: "tunnels", column: "sourceDrawerId", id: childID, filter: [
                    .eq(Column(table: "tunnels", name: "kind_id"), .int(Int64(TunnelKind.parent.rawValue))),
                    .isNull(Column(table: "tunnels", name: "tombstonedAt")),
                ], rows: txn.rowStore)
                guard parents.isEmpty else {
                    throw LocusKitError.invalidContent("Drawer \(childID) already has a parent tunnel")
                }
            }
            let stamped = try await Self.stampedTunnel(tunnel, rows: txn.rowStore)
            let writes = TunnelAuditVocabulary.slots.map { slot in
                let bitmap: Int64
                switch slot.column {
                case .adjective: bitmap = stamped.adjectiveBitmap
                case .operational: bitmap = stamped.operationalBitmap
                case .provenance: bitmap = stamped.provenanceBitmap
                }
                return FieldWrite(slot: slot, value: BitField.extractField(bitmap, shift: slot.shift, width: slot.width))
            }
            let event = try AuditGate.admit(
                estateUuid: estate, rowId: RowKeyDerivation.deterministicRowKey(from: stamped.id),
                nounType: .tunnel, verb: .capture, prior: nil, priorLatticeAnchor: nil,
                writes: writes, afterLatticeAnchor: SubstrateTypes.LatticeAnchor(udcCode: 0), vocabulary: vocab,
                hlc: stamp, actor: changedBy, event: nil, reason: nil
            ).mapError { LocusKitError.invalidContent("Tunnel capture rejected by gate: \($0)") }.get()
            // Capture starts from zero. Require an exact snapshot so bits
            // outside the vocabulary cannot silently disappear from the audit.
            guard event.afterBitmaps.adjective == stamped.adjectiveBitmap,
                  event.afterBitmaps.operational == stamped.operationalBitmap,
                  event.afterBitmaps.provenance == stamped.provenanceBitmap else {
                throw LocusKitError.invalidContent("Tunnel bitmap contains undeclared fields")
            }
            _ = try await txn.rowStore.insert(table: "tunnels", values: Self.tunnelValues(stamped))
            try await txn.auditLog.append(event)
            return stamped
        }
        emitTunnelAdd(now: stored.filedAt.timeIntervalSince1970, estateTag: estate.uuidString)
        return stored
    }
}
