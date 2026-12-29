// DrawerStore+gatedColumnWrite.swift
//
// `gatedColumnWrite`: the gated write of one bitmap column.
// `gatedColumnWrite` is one function of 142 lines with its doc comment; with this
// header and the imports the file passes 150 lines, and the function stays whole
// under the small-files conversion's no-logic-change rule.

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
    /// Decompose a whole-column replacement value into per-field FieldWrites
    /// for that column's declared slots, then route through the gate. Each
    /// field is validated and the basis combination is checked, which a bare
    /// whole-column write would skip. The state
    /// field (adjective 0-5) is verb-driven and is NEVER written by a
    /// field-edit mutator — it is excluded, so a field edit cannot move
    /// state (the gate's verb/state-consistency would reject it anyway).
    ///
    /// Slots for a column: adjective non-state slots are the substrate
    /// basis (sensitivity/exportability/trust/flags); operational and
    /// provenance slots are LocusKit's frozen union.
    func gatedColumnWrite(
        drawerId: String,
        column: FieldSlot.Column,
        newColumnValue: Int64,
        changedBy: String,
        reason: String? = nil,
        now: Date
    ) async throws {
        let rowUuid = try Self.requireUuid(drawerId, label: "drawerId")
        let estate = estateUuid
        let vocab = vocabulary
        let nowMillis = EpochMillis.from(now)
        let stamp = try hlc.stamp(now: nowMillis)

        // The declared slots for this column, excluding the verb-driven
        // state field. Read each slot's value out of the incoming column
        // value and emit a FieldWrite; the gate RMWs + validates each.
        let slots = Self.declaredSlots(for: column)
            .filter { !($0.column == .adjective && $0.shift == 0) } // exclude state
        let writes = slots.map { slot in
            FieldWrite(slot: slot,
                       value: BitField.extractField(newColumnValue, shift: slot.shift, width: slot.width))
        }
        // An adjective write that changes any access field (bits 6-23) is a
        // source re-grade (`FactSourceRegrade`), which appends one event per
        // fact it writes, and one more per accepted fact a tightening demotes.
        // The closure below cannot reach this actor's clock, so one stamp per
        // possible event (`FactSourceRegrade.eventCount`) is reserved here,
        // after the drawer's own stamp, plus a margin for facts filed between
        // this count and the transaction. Each event gets its own HLC because
        // the audit cursor is exclusive across ties. The non-state slots the
        // gate writes are read from `newColumnValue`, so its access fields are
        // the merged ones; a write that is no re-grade reserves nothing. A
        // re-grade that only appears inside the transaction (the drawer moved
        // between this read and it) finds no stamps and refuses with "retry".
        var reserved: [HLC] = []
        if column == .adjective,
           let prior = try await LocusID.preferredRow(table: "drawers", id: drawerId, rows: storage.rowStore),
           FactSourceRegrade.triggers(prior: Self.int64(prior["adjectiveBitmap"]), after: newColumnValue) {
            let facts = try await FactSourceRegrade.coveredFacts(sourceID: drawerId, rows: storage.rowStore,
                includingAccepted: FactSourceRegrade.tightens(prior: Self.int64(prior["adjectiveBitmap"]),
                                                              after: newColumnValue))
            for _ in 0..<(FactSourceRegrade.eventCount(facts) + Self.regradeStampMargin) {
                try reserved.append(hlc.stamp(now: nowMillis))
            }
        }
        let regradeStamps = ReservedStamps(reserved)

        try await sourceTransaction(isolation: .serializable, now: now) { txn in
            let row = try await LocusID.preferredRow(table: "drawers", id: drawerId, rows: txn.rowStore)
            guard let row else {
                throw LocusKitError.drawerNotFound(id: drawerId)
            }
            let prior = BitmapFields(
                adjective: UInt64(bitPattern: Self.int64(row["adjectiveBitmap"])),
                operational: UInt64(bitPattern: Self.int64(row["operationalBitmap"])),
                provenance: UInt64(bitPattern: Self.int64(row["provenance"])))
            let anchor = SubstrateTypes.LatticeAnchor.udc(Self.string(row["udcCode"]))
            // The vault-class mark (operational bit 30) is grow-only
            // (LOCUSKIT_SPEC § operationalBitmap bit 30): it has a vocabulary
            // slot, so the gate writes it from the caller's value, and a value
            // built without it would clear a held mark. Read inside this
            // transaction, a held bit 30 is kept on every operational write,
            // and so is the mark of a held row that is vault-sourced (it
            // matches the vault-import rule), so a write that moves the
            // capture channel cannot take an unmarked vault drawer out of the
            // rule: the write sets bit 30 instead.
            let heldVaultClass = column == .operational
                && VaultImportRule.isVaultSourced(operationalBitmap: Self.int64(row["operationalBitmap"]),
                                                  addedBy: Self.string(row["addedBy"]))
            // The ever-accepted mark (operational bit 31) is sticky the same
            // way (LOCUSKIT_SPEC § S-3 protects the row): a held bit 31, read in
            // this transaction, is written back as 1 whatever the caller sent.
            let heldEverAccepted = column == .operational
                && Self.int64(row["operationalBitmap"]) & DrawerFeatureFlags.everAccepted.rawValue != 0
            let gatedWrites = writes.map { write -> FieldWrite in
                guard write.slot.column == .operational else { return write }
                if heldVaultClass && write.slot.shift == 30 { return FieldWrite(slot: write.slot, value: 1) }
                if heldEverAccepted && write.slot.shift == 31 { return FieldWrite(slot: write.slot, value: 1) }
                return write
            }

            // A field edit preserves state: .mutate is a self-loop on active,
            // pending, contested and accepted; every other state is refused.
            let result = AuditGate.admit(
                estateUuid: estate, rowId: rowUuid, nounType: .drawer, verb: .mutate,
                prior: prior, priorLatticeAnchor: anchor, writes: gatedWrites,
                afterLatticeAnchor: anchor, vocabulary: vocab, hlc: stamp, actor: changedBy, event: nil, reason: reason)
            let event: AuditEvent
            switch result {
            case .success(let e): event = e
            case .failure(let v):
                throw LocusKitError.invalidContent("\(column) mutation rejected by gate: \(v)")
            }
            // Materialized projection: write the merged column back.
            let columnName: String = {
                switch column {
                case .adjective: return "adjectiveBitmap"
                case .operational: return "operationalBitmap"
                case .provenance: return "provenance"
                }
            }()
            let merged: Int64 = {
                switch column {
                case .adjective: return event.afterBitmaps.adjective
                case .operational: return event.afterBitmaps.operational
                case .provenance: return event.afterBitmaps.provenance
                }
            }()
            _ = try await txn.rowStore.update(
                table: "drawers", values: [columnName: .bitmap(merged)],
                where: .eq(Column(table: "drawers", name: "id"), .text(Self.string(row["id"])))) // id-binding: stored-row key
            try await refreshContentFingerprint(drawerId: drawerId, txn: txn)
            try await txn.auditLog.append(event)
            // An access-field change re-grades the drawer's facts in this
            // same transaction (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE); a
            // tightening also contests the accepted facts it reaches, and the
            // count of those, with the count of facts whose filed-access floor
            // held them above a relaxation (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE,
            // Count), is logged.
            if column == .adjective,
               FactSourceRegrade.triggers(prior: Self.int64(row["adjectiveBitmap"]), after: merged) {
                let outcome = try await FactSourceRegrade.apply(sourceID: drawerId,
                    priorSource: Self.int64(row["adjectiveBitmap"]), rows: txn.rowStore, auditLog: txn.auditLog,
                    estateUuid: estate, actor: changedBy, stamp: regradeStamps.next)
                if let summary = outcome.summary {
                    drawerStoreLog.info("source re-grade: \(summary, privacy: .public)")
                }
            }
        }
    }
}
