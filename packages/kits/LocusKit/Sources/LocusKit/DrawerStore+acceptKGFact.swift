// DrawerStore+acceptKGFact.swift
//
// `acceptKGFact`: accept one fact with its audit event.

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
    /// Accept a provisional KGFact (contract 2.0.0 C17): clear
    /// `isProvisional` (operational bit 15) and record the accept as one
    /// sealed audit event, actor `changedBy`, reason `"accepted"`.
    ///
    /// Routes through `AuditGate.admit` with verb `.mutate`, a self-loop on
    /// each Cluster-A state (active, pending, contested, accepted), so a
    /// withdrawn fact, or one in any other Cluster-B or Cluster-C state, is
    /// refused by the row-state automaton. The write addresses the
    /// estate vocabulary's operational `feature_flags` slot (bits 12–23):
    /// the vocabulary declares no kg_facts-specific operational slot, and
    /// this one is a value-unconstrained bitset that covers bit 15. The
    /// audit entry records only the fact review bits
    /// (`KGFact.reviewBitsMask`): its before and after operational
    /// snapshots carry bit 15 and nothing else. The stored row clears bit 15
    /// and keeps every other bit: the confidence band's top bit (12),
    /// `isCanonical` (13), `factVectorsIndexed` (14) and the free bits.
    ///
    /// - Throws: `LocusKitError.invalidContent` when the fact is absent,
    ///   is not provisional (`"kgFact is not provisional: <id>"`), or the
    ///   gate refuses the write.
    public func acceptKGFact(id: String, changedBy: String, now: Date) async throws {
        try Self.validateNonEmpty(id, label: "id")
        try Self.validateNonEmpty(changedBy, label: "changedBy")
        let rowKey = RowKeyDerivation.deterministicRowKey(from: id)
        let nowMillis = EpochMillis.from(now)
        let stamp = try hlc.stamp(now: nowMillis)
        let estate = estateUuid
        let vocab = vocabulary
        // The declared slot itself, so the gate's vocabulary lookup matches it exactly.
        guard let flagsSlot = LocusKitVocabulary.unionSlots.first(where: { $0.label == "feature_flags" }) else {
            throw LocusKitError.invalidContent("operational feature_flags slot is not declared")
        }
        try await sourceTransaction(isolation: .serializable, now: now) { txn in
            let rows = try await txn.rowStore.query(
                table: "kg_facts",
                where: .eq(Column(table: "kg_facts", name: "id"), .text(id))
            )
            guard let row = rows.first else {
                throw LocusKitError.invalidContent("kgFact not found: \(id)")
            }
            let priorOp = Self.int64(row["operationalBitmap"])
            guard priorOp & KGFact.provisionalMask != 0 else {
                throw LocusKitError.invalidContent("kgFact is not provisional: \(id)")
            }
            // The audit entry records only the fact review bits: the gate sees the
            // operational bitmap masked to `KGFact.reviewBitsMask`, so bit 14
            // (`factVectorsIndexed`), the extraction axes and the free bits stay out
            // of the review record. The row keeps every other bit (written below).
            let priorReview = priorOp & KGFact.reviewBitsMask
            let prior = BitmapFields(
                adjective:   UInt64(bitPattern: Self.int64(row["adjectiveBitmap"])),
                operational: UInt64(bitPattern: priorReview),
                provenance:  UInt64(bitPattern: Self.int64(row["provenanceBitmap"]))
            )
            // The lattice anchor is the source drawer's, as in `withdrawKGFact`;
            // null when unanchored.
            let sourceDrawerID = Self.string(row["sourceDrawerID"])
            var anchor = SubstrateTypes.LatticeAnchor(udcCode: 0, qidPointer: 0)
            if !sourceDrawerID.isEmpty, let drawerRow = try await LocusID.preferredRow(table: "drawers", id: sourceDrawerID, rows: txn.rowStore) {
                anchor = SubstrateTypes.LatticeAnchor.udcQid(
                    Self.string(drawerRow["udcCode"]), qid: Self.string(drawerRow["wikidataQID"]))
            }
            let flags = BitField.extractField(priorReview, shift: flagsSlot.shift, width: flagsSlot.width)
            let cleared = flags & ~(Int64(1) << Int64(KGFact.provisionalBit - flagsSlot.shift))
            let result = AuditGate.admit(
                estateUuid: estate,
                rowId: rowKey,
                nounType: .kgFact,
                verb: .mutate,
                prior: prior,
                priorLatticeAnchor: anchor,
                writes: [FieldWrite(slot: flagsSlot, value: cleared)],
                afterLatticeAnchor: anchor,
                vocabulary: vocab,
                hlc: stamp,
                actor: changedBy,
                event: nil,
                reason: "accepted"
            )
            let event: AuditEvent
            switch result {
            case .success(let e): event = e
            case .failure(let v):
                throw LocusKitError.invalidContent("kgFact accept rejected by gate: \(v)")
            }
            // The row clears bit 15 and keeps every other bit, which the
            // masked audit snapshot does not carry.
            _ = try await txn.rowStore.update(
                table: "kg_facts",
                values: ["operationalBitmap": .bitmap(priorOp & ~KGFact.provisionalMask)],
                where: .eq(Column(table: "kg_facts", name: "id"), .text(id))
            )
            try await txn.auditLog.append(event)
        }
    }
}
