// FactSourceRegrade+write.swift: one function of 154 lines (doc comment included); stays whole under the small-files conversion's no-logic-change rule.

import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

extension FactSourceRegrade {
    /// Re-grades one stored fact against its source row: an active, pending or
    /// contested fact takes the stricter of `merge` and its filed-access floor
    /// (`floor(operational:adjective:source:)`, an unrecorded one read against
    /// `priorSource`, or the source now when that is nil) on each field; an
    /// accepted one takes `stricter`, contested. No write when that leaves it
    /// equal and its floor needs no write (below); otherwise
    /// one row update, with a demotion event first for an accepted fact and
    /// then the re-grade event, each with its own stamp. The write records the
    /// floor in operational bits 17-36 (`recordingFloor`) when it was not
    /// recorded yet: the fields the fact held stricter than its source before
    /// this write, which no earlier write moved, so they are the fields it was
    /// filed stricter than its source. A demoted fact's floor becomes the
    /// stricter of that floor and the access it held while accepted, on every
    /// field (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor, Demoted), recorded by
    /// the demotion event. A non-accepted write without `floorOverride` records
    /// a stored floor as `floor` reads it through `withoutI22`; a demotion
    /// records the stricter of that floor and the accepted access. Both set bit
    /// 36 (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor; S-289).
    ///
    /// A fact whose access is left equal is still written when its floor
    /// alone needs recording: an unrecorded floor holding a field (it would
    /// otherwise be read against a later source), or `floorOverride`, the
    /// upgrade repair's floor derived against the source at filing time
    /// (`LaxFactRegrade`), which replaces the stored floor, or records one
    /// where none was, when it differs from the stored operational bits. That
    /// event's reason is `floorRecordedReason`; the re-grade event's reason
    /// ends with `note` (empty, the repair's `floorReadTodayNote`, or its
    /// `trailClearedNote(_:)`).
    /// The returned `heldUp` says whether the floor stopped a relaxation of
    /// this fact (`floorHeld`), written or not.
    static func write(fact row: StorageRow, source: StorageRow, sourceID: String, priorSource: Int64?,
                              landing: Bool = false, floorOverride: Int64? = nil, note: String = "",
                              merge: (Int64, Int64) -> Int64, reason: String, rows: any RowStore,
                              auditLog: any AuditLog, estateUuid: UUID, actor: String,
                              stamp: () throws -> HLC) async throws -> (write: FactWrite, heldUp: Bool) {
        let id = string(row["id"])
        let prior = int64(row["adjectiveBitmap"])
        let operational = int64(row["operationalBitmap"])
        let accepted = isAccepted(prior)
        let sourceAdjective = int64(source["adjectiveBitmap"])
        let filedFloor = floorOverride
            ?? floor(operational: operational, adjective: landing ? arrived(sent: prior, held: sourceAdjective) : prior,
                     source: priorSource ?? sourceAdjective)
        // An accepted fact takes the stricter of its own access and the
        // source's on each field, never `merge`'s copy: it moves only when the
        // source is stricter somewhere, and nothing about it widens. Any other
        // fact takes `merge`, raised to its floor on each field, so a relaxed
        // source lowers it to the source's access except on its floored fields
        // (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor), and a tightened one
        // still reaches it.
        let mergedBySource = merge(prior, sourceAdjective)
        let merged = accepted ? stricter(fact: prior, source: sourceAdjective)
                              : stricter(fact: mergedBySource, source: filedFloor)
        let heldUp = !accepted && floorHeld(prior: prior, merged: mergedBySource, floored: merged)
        let floored = recordingFloor(operational,
            access: accepted ? stricter(fact: filedFloor, source: prior) : filedFloor)
        // A floor alone is written in two cases. The repair's floor
        // (`floorOverride`, derived against the source at filing time) is
        // written when it differs from the stored one or none is stored. An
        // unrecorded floor holding a field is recorded now, whatever the
        // access does: it is read against the source before this write, and a
        // later write would read it against this write's source instead, so a
        // fact filed secret under a normal source, left equal by a tightening
        // to secret, would lose its floor on the relaxation that follows.
        let recordsFloor = !accepted && floored != operational
            && (floorOverride != nil
                || (KGFact.accessFloor(operational: operational) == nil && filedFloor != laxestAccess))
        guard merged != prior || recordsFloor else { return (.unchanged, heldUp) }
        let provenance = int64(row["provenanceBitmap"])
        let after: Int64
        do {
            // The written row of a demotion passes the table check here; the
            // demotion event's bitmaps (state moved, access as it was) pass it
            // in the gate (`demotionEvent`).
            after = accepted ? try demoted(merged, operational: floored, provenance: provenance) : merged
            // An undeclared state raw is refused here, never read as active. No
            // route reaches this guard today: every caller filters to states 0-3
            // and the merges keep the state bits, so it is a defence, not a path.
            guard declaredState(after) != nil else {
                throw RowStateError.violatesInvariant("undeclared state raw")
            }
        } catch {
            throw LocusKitError.invalidContent("fact re-grade rejected for \(id): \(error)")
        }
        let anchor = SubstrateTypes.LatticeAnchor.udcQid(string(source["udcCode"]), qid: string(source["wikidataQID"]))
        let rowKey = RowKeyDerivation.deterministicRowKey(from: id)
        var before = (prior, operational)
        if accepted {
            // The demotion moves the state field and records the floor.
            let contested = (prior & ~stateField) | Int64(RowState.contested.rawValue)
            let hlc = try stamp()
            let demotion: AuditEvent
            do {
                demotion = try demotionEvent(estateUuid: estateUuid, factID: id, hlc: hlc,
                    before: (prior, operational, provenance), after: (contested, floored, provenance),
                    anchor: anchor, actor: actor, reason: reason)
            } catch LocusKitError.invalidContent(let detail) {
                throw LocusKitError.invalidContent("fact re-grade rejected for \(id): \(detail)")
            }
            try await auditLog.append(demotion)
            before = (contested, floored)
        }
        let eventReason = (after == prior ? floorRecordedReason(sourceID) : "access re-derived from source \(sourceID)") + note
        let beforeBitmaps = (before.0, before.1, provenance)
        let afterBitmaps = (after, floored, provenance)
        let vocabulary: Vocabulary
        do {
            vocabulary = try demotionVocabulary()
        } catch {
            throw LocusKitError.invalidContent(
                "fact re-grade rejected for \(id): the re-grade vocabulary does not freeze: \(error)")
        }
        func column(_ bits: (Int64, Int64, Int64), _ slot: FieldSlot) -> Int64 {
            switch slot.column {
            case .adjective: return bits.0
            case .operational: return bits.1
            case .provenance: return bits.2
            }
        }
        // The gate preserves unaddressed bits. Its result must equal the stored
        // row so a change outside the vocabulary cannot bypass admission.
        let writes = Vocabulary.basis.union(vocabulary.union).compactMap { slot -> FieldWrite? in
            let value = BitField.extractField(column(afterBitmaps, slot), shift: slot.shift, width: slot.width)
            guard value != BitField.extractField(column(beforeBitmaps, slot), shift: slot.shift, width: slot.width) else {
                return nil
            }
            return FieldWrite(slot: slot, value: value)
        }
        let result = AuditGate.admit(estateUuid: estateUuid, rowId: rowKey, nounType: .kgFact, verb: .mutate,
            prior: BitmapFields(adjective: UInt64(bitPattern: beforeBitmaps.0),
                                operational: UInt64(bitPattern: beforeBitmaps.1),
                                provenance: UInt64(bitPattern: beforeBitmaps.2)),
            priorLatticeAnchor: anchor, writes: writes, afterLatticeAnchor: anchor, vocabulary: vocabulary,
            hlc: try stamp(), actor: actor, event: verb, reason: eventReason)
        let event: AuditEvent
        switch result {
        case .success(let admitted): event = admitted
        case .failure(.basisViolation(let error)):
            throw LocusKitError.invalidContent("fact re-grade rejected for \(id): \(error)")
        case .failure(let violation):
            throw LocusKitError.invalidContent("fact re-grade rejected for \(id): the write gate refuses "
                + refusalKind(violation))
        }
        guard event.afterBitmaps == afterBitmaps else {
            throw LocusKitError.invalidContent(
                "fact re-grade rejected for \(id): it changes bits the write gate does not declare")
        }
        var values: [String: TypedValue] = ["adjectiveBitmap": .bitmap(after)]
        if floored != operational { values["operationalBitmap"] = .bitmap(floored) }
        _ = try await rows.update(table: "kg_facts", values: values,
            where: .eq(Column(table: "kg_facts", name: "id"), .text(id)))
        try await auditLog.append(event)
        return (accepted ? .demoted : .regraded, heldUp)
    }
}
