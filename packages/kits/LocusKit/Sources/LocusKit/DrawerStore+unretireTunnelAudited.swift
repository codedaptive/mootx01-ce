// DrawerStore+unretireTunnelAudited.swift
//
// `unretireTunnelAudited`: Clear retirement bit 13 and append a mutate event in one serializable
// source transaction (LOCUSKIT_SPEC I-8, § 5, Audited tunnel insert and unretire).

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
    /// Clear retirement bit 13 and append a mutate event in one serializable
    /// source transaction (LOCUSKIT_SPEC I-8, § 5, Audited tunnel insert and unretire). Missing or tombstoned
    /// rows throw `tunnelNotFound`; a UUID held by more than one live row in
    /// different cases throws `invalidContent` before any write or event; an
    /// already-clear row is returned without a write or event. Every other
    /// stored field is preserved, including
    /// lifecycle, reserved bits and undeclared operational/provenance raws.
    public func unretireTunnelAudited(id: String, changedBy: String, now: Date) async throws -> Tunnel {
        try Self.validateNonEmpty(id, label: "id")
        try Self.validateNonEmpty(changedBy, label: "changedBy")
        let vocab = try TunnelAuditVocabulary.frozen.mapError {
            LocusKitError.invalidContent("Tunnel vocabulary failed to freeze: \($0)")
        }.get()
        let stamp = try hlc.stamp(now: EpochMillis.from(now))
        let estate = estateUuid
        return try await sourceTransaction(isolation: .serializable, now: now) { txn in
            let rows = try await LocusID.matchingRows(
                table: "tunnels", column: "id", id: id, filter: [.isNull(Column(table: "tunnels", name: "tombstonedAt"))], rows: txn.rowStore)
            guard let row = rows.first else { throw LocusKitError.tunnelNotFound(id: id) }
            // Two live rows holding one UUID in different cases leave no single
            // row to unretire; picking one would depend on backend row order.
            guard rows.count == 1 else {
                throw LocusKitError.invalidContent("Tunnel id \(id) matches \(rows.count) live rows")
            }
            let existing = try Self.tunnelFromRow(row)
            guard existing.isRetired else { return existing }
            // Only retirement is submitted, against the complete stored
            // triple. Rebuilding declared slots would erase legacy bits.
            let event = try AuditGate.admit(
                estateUuid: estate, rowId: RowKeyDerivation.deterministicRowKey(from: existing.id),
                nounType: .tunnel, verb: .mutate,
                prior: BitmapFields(adjective: UInt64(bitPattern: existing.adjectiveBitmap),
                                    operational: UInt64(bitPattern: existing.operationalBitmap),
                                    provenance: UInt64(bitPattern: existing.provenanceBitmap)),
                priorLatticeAnchor: SubstrateTypes.LatticeAnchor(udcCode: 0),
                writes: [FieldWrite(slot: TunnelAuditVocabulary.retiredSlot, value: 0)],
                afterLatticeAnchor: SubstrateTypes.LatticeAnchor(udcCode: 0), vocabulary: vocab,
                hlc: stamp, actor: changedBy, event: nil, reason: nil
            ).mapError { LocusKitError.invalidContent("Tunnel unretire rejected by gate: \($0)") }.get()
            _ = try await txn.rowStore.update(
                table: "tunnels", values: ["operationalBitmap": .bitmap(event.afterBitmaps.operational)],
                where: .eq(Column(table: "tunnels", name: "id"), .text(existing.id)))
            try await txn.auditLog.append(event)
            return existing.withUnretired()
        }
    }
}
