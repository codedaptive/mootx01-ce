// DrawerStore+MutateStateBody.swift
//
// The body of `mutateState`, under its transaction.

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
    /// The transaction body of `mutateState`, for the caller's transaction.
    /// Validates the arguments and stamps the HLC now (actor state, so before
    /// the @Sendable closure); the closure reads the row, admits the state
    /// change through the gate, writes the projection and appends the event,
    /// all through the transaction it is given. Only predecessor flips surface
    /// gate refusals as `LocusKitError.disciplineViolation`.
    func mutateStateBody(
        drawerId: String,
        to newState: State,
        via verb: RowVerb,
        changedBy: String,
        reason: String?,
        now: Date,
        isPredecessorFlip: Bool
    ) throws -> @Sendable (any StorageTransaction) async throws -> Void {
        try Self.validateNonEmpty(drawerId, label: "drawerId")
        try Self.validateNonEmpty(changedBy, label: "changedBy")

        // Stamp the ingest clock once for this write: one tick per logical
        // mutation, drawn before the transaction closure opens.
        let nowMillis = EpochMillis.from(now)
        let stamp = try hlc.stamp(now: nowMillis)
        let rowUuid = try Self.requireUuid(drawerId, label: "drawerId")
        let estate = estateUuid
        let vocab = vocabulary
        // ──────────────────────────────────────────────────────────────
        // Quis custodiet ipsos custodes? Who watches the watchmen's
        // bitmaps? The SwiftSyntax Guardian does — maintainer tooling.
        //
        // The stateSlot legalValues below duplicate the State enum raws
        // from LocusKit/Adjectives.swift. DrawerStore cannot use State
        // directly because FieldSlot takes Set<Int64>, not Set<State>.
        // Touch one side and the Guardian warns at your desk, before it
        // ships. Test backstop: GuardianPairParityTests.
        //
        // @guardian-pair: drawerstore-mutate-state DrawerStore.mutateState.stateSlot.legalValues <-> State.allCases (raw set equality)
        // ──────────────────────────────────────────────────────────────
        let stateSlot = FieldSlot(column: .adjective, shift: 0, width: 6,
                                  label: "state",
                                  legalValues: [0, 1, 2, 3, 16, 17, 18, 19, 32, 33])

        return { txn in
            let row = try await LocusID.preferredRow(table: "drawers", id: drawerId, rows: txn.rowStore)
            guard let row else {
                throw LocusKitError.drawerNotFound(id: drawerId)
            }
            let priorBitmap = Self.int64(row["adjectiveBitmap"])
            let priorOperational = Self.int64(row["operationalBitmap"])
            let priorProvenance = Self.int64(row["provenance"])
            let prior = BitmapFields(
                adjective: UInt64(bitPattern: priorBitmap),
                operational: UInt64(bitPattern: priorOperational),
                provenance: UInt64(bitPattern: priorProvenance)
            )
            // mutateState does not touch the drawer's lattice anchor, so
            // before and after anchors are the row's current udcCode.
            let anchor = SubstrateTypes.LatticeAnchor.udc(Self.string(row["udcCode"]))

            // Route the state change through the substrate write gate:
            // it RMWs the state field into the snapshot, runs the basis
            // automaton and I-22, enforces the verb/state consistency, and
            // emits the sealed snapshot event. Verb-driven state is expressed
            // as a FieldWrite.
            //
            // A move into or out of accepted also sets the sticky
            // ever-accepted bit 31 (LOCUSKIT_SPEC § S-3 protects the row) as a
            // second FieldWrite in the same admit, so the sealed event records
            // the mark with the state move and the audit fold agrees with the
            // row.
            var writes = [FieldWrite(slot: stateSlot, value: Int64(newState.rawValue))]
            let acceptedRaw = Int64(State.accepted.rawValue)
            if BitField.extractField(priorBitmap, shift: 0, width: 6) == acceptedRaw
                || Int64(newState.rawValue) == acceptedRaw {
                writes.append(FieldWrite(slot: LocusKitVocabulary.everAcceptedSlot, value: 1))
            }
            let result = AuditGate.admit(
                estateUuid: estate,
                rowId: rowUuid,
                nounType: .drawer,
                verb: verb,
                prior: prior,
                priorLatticeAnchor: anchor,
                writes: writes,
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
                if isPredecessorFlip {
                    throw LocusKitError.disciplineViolation(
                        from: Int(priorBitmap & 0x3F),
                        to: State.superseded.rawValue,
                        reason: "\(v)"
                    )
                }
                throw LocusKitError.invalidContent("state mutation rejected by gate: \(v)")
            }

            // Materialized projection: write the merged snapshot to the
            // live drawers row (the O(1) read target). Append the sealed
            // event to the audit log (the source of truth). The operational
            // column is written from the event too, so a bit 31 the gate set
            // lands with the state.
            _ = try await txn.rowStore.update(
                table: "drawers",
                values: ["adjectiveBitmap": .bitmap(event.afterBitmaps.adjective),
                         "operationalBitmap": .bitmap(event.afterBitmaps.operational)],
                where: .eq(Column(table: "drawers", name: "id"), .text(Self.string(row["id"]))) // id-binding: stored-row key
            )
            try await self.refreshContentFingerprint(drawerId: drawerId, txn: txn)
            try await txn.auditLog.append(event)
        }
    }
}
