// DrawerStore+withdrawKGFact.swift
//
// `withdrawKGFact`: withdraw one fact with its audit event.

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
    /// Transition a KGFact's state to withdrawn and write a sealed audit row.
    ///
    /// Sets bits 0–5 of `adjectiveBitmap` to `State.withdrawn.rawValue` (18).
    /// That raw lands in RowState Cluster B (declared 16-19, outside
    /// `DeclaredStateRaws.currentlyBelieved`), so the fact is excluded
    /// from `allKGFacts` active recall. The row is not deleted — retirement
    /// is a state transition that preserves the audit trail.
    ///
    /// The state change is routed through `AuditGate.admit` (verb `.retract`;
    /// the gate admits it from active, pending, contested or accepted to
    /// withdrawn and refuses it from any other state) so the substrate emits a sealed
    /// `_storagekit_audit` row. The gate uses the source drawer's lattice
    /// anchor when available; a null anchor is used when `sourceDrawerID` is
    /// empty or the drawer is not found.
    ///
    /// - Parameters:
    ///   - id: The KGFact row identifier.
    ///   - changedBy: Actor performing the withdrawal (required, non-empty).
    ///   - reason: Optional human-readable explanation for the withdrawal.
    ///   - now: The wall-clock instant for the HLC tick (must be passed deterministically).
    /// - Throws: `LocusKitError.invalidContent` if no fact with `id` exists or
    ///   the gate rejects the transition.
    public func withdrawKGFact(id: String, changedBy: String, reason: String? = nil, now: Date) async throws {
        try Self.validateNonEmpty(id, label: "id")
        try Self.validateNonEmpty(changedBy, label: "changedBy")

        // Derive the canonical row key for the audit log (UUID passthrough for
        // UUID-shaped IDs; SHA-256 truncated name-based UUID for arbitrary strings).
        let rowKey = RowKeyDerivation.deterministicRowKey(from: id)

        // Stamp the ingest clock once, before the transaction closure opens.
        let nowMillis = EpochMillis.from(now)
        let stamp = try hlc.stamp(now: nowMillis)
        let estate = estateUuid
        let vocab = vocabulary

        // State slot: bits 0-5 of adjective bitmap (6-bit state field).
        // legalValues duplicate the State.allCases raws from LocusKit/Adjectives.swift; the actual
        // gate check uses the basis slot's legalValues so this set is only
        // needed so FieldSlot.admits() does not reject the query.
        // @guardian-pair: drawerstore-withdraw-kgfact DrawerStore.withdrawKGFact.stateSlot.legalValues <-> State.allCases (raw set equality)
        let stateSlot = FieldSlot(column: .adjective, shift: 0, width: 6,
                                  label: "state",
                                  legalValues: [0, 1, 2, 3, 16, 17, 18, 19, 32, 33])

        try await sourceTransaction(isolation: .serializable, now: now) { txn in
            // Fetch the current kg_facts row to read prior bitmaps.
            let rows = try await txn.rowStore.query(
                table: "kg_facts",
                where: .eq(Column(table: "kg_facts", name: "id"), .text(id))
            )
            guard let row = rows.first else {
                throw LocusKitError.invalidContent("kgFact not found: \(id)")
            }
            let priorAdj  = Self.int64(row["adjectiveBitmap"])
            let priorOp   = Self.int64(row["operationalBitmap"])
            let priorProv = Self.int64(row["provenanceBitmap"])
            let prior = BitmapFields(
                adjective:   UInt64(bitPattern: priorAdj),
                operational: UInt64(bitPattern: priorOp),
                provenance:  UInt64(bitPattern: priorProv)
            )

            // Derive the lattice anchor from the source drawer when available.
            // KGFact rows do not carry their own UDC/QID; the source drawer is
            // the canonical anchor source. A null anchor (udcCode 0, qidPointer 0)
            // is used when sourceDrawerID is empty or the drawer cannot be found;
            // AuditGate.admit accepts null anchors without rejection.
            let sourceDrawerID = Self.string(row["sourceDrawerID"])
            let anchor: SubstrateTypes.LatticeAnchor
            if sourceDrawerID.isEmpty {
                anchor = SubstrateTypes.LatticeAnchor(udcCode: 0, qidPointer: 0)
            } else {
                if let drawerRow = try await LocusID.preferredRow(table: "drawers", id: sourceDrawerID, rows: txn.rowStore) {
                    anchor = SubstrateTypes.LatticeAnchor.udcQid(
                        Self.string(drawerRow["udcCode"]),
                        qid: Self.string(drawerRow["wikidataQID"])
                    )
                } else {
                    anchor = SubstrateTypes.LatticeAnchor(udcCode: 0, qidPointer: 0)
                }
            }

            // Route through the substrate write gate: validates the active→withdrawn
            // transition via RowStateAutomaton (verb .retract), enforces I-22 bitmap
            // invariants, and emits the sealed snapshot event.
            let result = AuditGate.admit(
                estateUuid: estate,
                rowId: rowKey,
                nounType: .kgFact,
                verb: .retract,
                prior: prior,
                priorLatticeAnchor: anchor,
                writes: [FieldWrite(slot: stateSlot, value: Int64(State.withdrawn.rawValue))],
                afterLatticeAnchor: anchor,
                vocabulary: vocab,
                hlc: stamp,
                actor: changedBy,
                event: nil,
                reason: reason
            )
            let event: AuditEvent
            switch result {
            case .success(let e): event = e
            case .failure(let v):
                throw LocusKitError.invalidContent("kgFact withdrawal rejected by gate: \(v)")
            }

            // Materialized projection: write the merged snapshot to the live kg_facts
            // row (the O(1) read target). Append the sealed event to the audit log
            // (the source of truth for this state transition).
            //
            // Bit 14 (`factVectorsIndexed`) is set on the retired row, outside the
            // gate like every write of that derived bit: a retired fact may hold
            // span vectors under any encoder lane (its current model's, or a
            // replaced model's left behind when `EncoderModelStore.activate`
            // cleared the bit before a re-encode), and a retired fact with the bit
            // set is exactly the span-encode duty's sweep item. The sweep deletes
            // under every lane and clears the bit, so each retirement is swept at
            // most once.
            _ = try await txn.rowStore.update(
                table: "kg_facts",
                values: [
                    "adjectiveBitmap": .bitmap(event.afterBitmaps.adjective),
                    "operationalBitmap": .bitmap(priorOp | KGFact.factVectorsIndexedFlag),
                ],
                where: .eq(Column(table: "kg_facts", name: "id"), .text(id))
            )
            try await txn.auditLog.append(event)
        }
    }
}
