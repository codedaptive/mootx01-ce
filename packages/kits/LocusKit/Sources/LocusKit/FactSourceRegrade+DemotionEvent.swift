import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

extension FactSourceRegrade {
    /// The filed-access floor as a gate slot: kg_facts operational bits 17-36
    /// (`KGFact.accessFloorMask`: the recorded flag 17, the floor's access
    /// fields 18-35, the per-field mark 36), any value that fits the width.
    /// Part of the kg_facts operational layout, declared here for the gated
    /// demotion and re-grade writers; kg_facts has no noun vocabulary that
    /// every kg_facts writer admits against:
    /// `LocusKitVocabulary` is the drawer layout, whose feature_flags (12-23),
    /// state_extension (24), lineage_clustering (25), vault_class (30) and
    /// ever_accepted (31) slots overlap these bits, so it cannot hold this
    /// slot, and a kg_facts row never passes through it on this path.
    static let accessFloorSlot = FieldSlot(column: .operational, shift: 17, width: 20, label: "access_floor")

    /// The vocabulary the demotion and re-grade are admitted against: the
    /// substrate basis (state, sensitivity, exportability, trust, flags) and
    /// `accessFloorSlot`, so both events record the floor they set through the
    /// gate (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts; Audit,
    /// Verb). Static and
    /// known-valid; a freeze failure throws
    /// rather than traps.
    static func demotionVocabulary() throws -> Vocabulary {
        switch VocabularyValidator.freeze(union: [accessFloorSlot]) {
        case .success(let vocabulary): return vocabulary
        case .failure(let error):
            throw LocusKitError.invalidContent("the demotion vocabulary does not freeze: \(error)")
        }
    }

    /// The demotion event of fact `factID`, admitted by the write gate
    /// (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts): `AuditGate.admit` on verb `contest` from `before`, event
    /// name `demotionVerb` and `reason` as given, so the floor repair
    /// (`LaxFactRegrade.reDerivedFloor`) still finds it by name. The writes
    /// are the slots of `demotionVocabulary` whose value differs between
    /// `before` and `after`: the state always, the floor on a held fact, the
    /// access fields on an arrival. The gate checks the `(accepted, contest)`
    /// edge, I-22 and each written value (a sensitivity, exportability or
    /// trust raw off its scale is refused), and the event it returns must
    /// carry exactly `after`, or the demotion throws: a change outside the
    /// declared slots is not written. The event ID is the gate's content ID.
    /// A refusal names neither the fact nor any bitmap value: on an arrival
    /// both come from the peer, and the seam's refusals name no sent value;
    /// the held writer adds its own fact's id.
    static func demotionEvent(estateUuid: UUID, factID: String, hlc: HLC,
                              before: (Int64, Int64, Int64), after: (Int64, Int64, Int64),
                              anchor: SubstrateTypes.LatticeAnchor, actor: String,
                              reason: String) throws -> AuditEvent {
        let vocabulary = try demotionVocabulary()
        func column(_ bits: (Int64, Int64, Int64), _ slot: FieldSlot) -> Int64 {
            switch slot.column {
            case .adjective: return bits.0
            case .operational: return bits.1
            case .provenance: return bits.2
            }
        }
        let writes = Vocabulary.basis.union(vocabulary.union).compactMap { slot -> FieldWrite? in
            let value = BitField.extractField(column(after, slot), shift: slot.shift, width: slot.width)
            guard value != BitField.extractField(column(before, slot), shift: slot.shift, width: slot.width) else {
                return nil
            }
            return FieldWrite(slot: slot, value: value)
        }
        let result = AuditGate.admit(estateUuid: estateUuid, rowId: RowKeyDerivation.deterministicRowKey(from: factID),
            nounType: .kgFact, verb: .contest,
            prior: BitmapFields(adjective: UInt64(bitPattern: before.0), operational: UInt64(bitPattern: before.1),
                                provenance: UInt64(bitPattern: before.2)),
            priorLatticeAnchor: anchor, writes: writes, afterLatticeAnchor: anchor, vocabulary: vocabulary,
            hlc: hlc, actor: actor, event: demotionVerb, reason: reason)
        let event: AuditEvent
        switch result {
        case .success(let admitted): event = admitted
        case .failure(let violation):
            throw LocusKitError.invalidContent("an accepted kg_facts row cannot be demoted: the write gate refuses "
                + refusalKind(violation))
        }
        guard event.afterBitmaps == after else {
            throw LocusKitError.invalidContent(
                "an accepted kg_facts row cannot be demoted: it changes bits the write gate does not declare")
        }
        return event
    }

    /// A gate refusal named by its kind and our own slot label, never by a
    /// written value (`GateViolation.description` prints the value).
    static func refusalKind(_ violation: GateViolation) -> String {
        switch violation {
        case .undeclaredField(let label): return "an undeclared field (\(label))"
        case .illegalValue(let label, _): return "an illegal value for field \(label)"
        case .basisViolation: return "the state transition"
        case .stateInconsistentWithVerb: return "a state the verb does not produce"
        case .unregisteredEventName: return "an unregistered event name"
        }
    }
}
