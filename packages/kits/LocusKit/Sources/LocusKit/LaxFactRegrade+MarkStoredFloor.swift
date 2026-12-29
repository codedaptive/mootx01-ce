import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

extension LaxFactRegrade {
    /// Marks a recorded whole floor without interpreting its payload. With no
    /// source there is no safe per-field derivation: the upgrade conservatively
    /// retains every stored floor bit, including undeclared raws and I-22 pairs.
    /// The gate validates the unchanged adjective, not the opaque floor payload.
    static func markStoredFloorWithoutSource(fact: StorageRow, sourceID: String,
        rows: any RowStore, auditLog: any AuditLog, estateUuid: UUID,
        stamp: () throws -> HLC) async throws -> Bool {
        let operational = FactSourceRegrade.int64(fact["operationalBitmap"])
        guard operational & KGFact.accessFloorRecordedMask != 0,
              operational & KGFact.accessFloorPerFieldMask == 0 else { return false }
        let id = FactSourceRegrade.string(fact["id"])
        let adjective = FactSourceRegrade.int64(fact["adjectiveBitmap"])
        let provenance = FactSourceRegrade.int64(fact["provenanceBitmap"])
        let marked = operational | KGFact.accessFloorPerFieldMask
        let after = (adjective, marked, provenance)
        let vocabulary: Vocabulary
        do {
            vocabulary = try FactSourceRegrade.demotionVocabulary()
        } catch {
            throw LocusKitError.invalidContent(
                "fact re-grade rejected for \(id): the re-grade vocabulary does not freeze: \(error)")
        }
        let anchor = SubstrateTypes.LatticeAnchor.udcQid("", qid: "")
        // Write the full 20-bit slot: writing only bit 36 would omit the stored
        // recorded flag and payload from the gate's declared floor assignment.
        let slot = FactSourceRegrade.accessFloorSlot
        let result = AuditGate.admit(estateUuid: estateUuid,
            rowId: RowKeyDerivation.deterministicRowKey(from: id), nounType: .kgFact, verb: .mutate,
            prior: BitmapFields(adjective: UInt64(bitPattern: adjective),
                                operational: UInt64(bitPattern: operational),
                                provenance: UInt64(bitPattern: provenance)),
            priorLatticeAnchor: anchor,
            writes: [FieldWrite(slot: slot, value: BitField.extractField(marked, shift: slot.shift, width: slot.width))],
            afterLatticeAnchor: anchor, vocabulary: vocabulary, hlc: try stamp(), actor: actor,
            event: FactSourceRegrade.verb,
            reason: "stored whole access floor marked per field without a source (sourceDrawerID: \(sourceID))")
        let event: AuditEvent
        switch result {
        case .success(let admitted): event = admitted
        case .failure(.basisViolation(let error)):
            throw LocusKitError.invalidContent("fact re-grade rejected for \(id): \(error)")
        case .failure(let violation):
            throw LocusKitError.invalidContent("fact re-grade rejected for \(id): the write gate refuses "
                + FactSourceRegrade.refusalKind(violation))
        }
        guard event.afterBitmaps == after else {
            throw LocusKitError.invalidContent(
                "fact re-grade rejected for \(id): it changes bits the write gate does not declare")
        }
        _ = try await rows.update(table: "kg_facts", values: ["operationalBitmap": .bitmap(marked)],
            where: .eq(Column(table: "kg_facts", name: "id"), .text(id)))
        try await auditLog.append(event)
        return true
    }
}
