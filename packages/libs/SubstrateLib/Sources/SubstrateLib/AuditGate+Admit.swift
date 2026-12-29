// AuditGate+Admit.swift
//
// `AuditGate.admit`, the write gate's one entry point.

import Foundation
import SubstrateTypes
import SubstrateKernel

extension AuditGate {
    /// Admit a write. Pure: validates vocabulary + value, merges into
    /// `prior`, validates the basis, assigns a deterministic content-ID,
    /// and returns the canonical snapshot event — or a violation,
    /// leaving the caller to abort its transaction.
    ///
    /// `verb` drives the state check. `event` is the verb name the event
    /// records, nil for `verb`'s own token; any other name must be registered
    /// for `verb` in `recordedEventNames` or the write is refused
    /// (`unregisteredEventName`). A writer whose event has its own name
    /// (`contestFromSourceRegrade` on `.contest`, or `regradeFromSource` on
    /// `.mutate`) passes it here, and the content ID is computed over the
    /// recorded name, so the ID always matches the stored event. `reason` is
    /// the caller's annotation, recorded as given and not part of the content ID.
    /// Neither has a default, so a writer states both.
    public static func admit(
        estateUuid: UUID,
        rowId: UUID,
        nounType: NounType,
        verb: RowVerb,
        prior: BitmapFields?,
        priorLatticeAnchor: LatticeAnchor?,
        writes: [FieldWrite],
        afterLatticeAnchor: LatticeAnchor,
        vocabulary: Vocabulary,
        hlc: HLC,
        actor: String,
        event: String?,
        reason: String?
    ) -> Result<AuditEvent, GateViolation> {

        // 0. Recorded name: the verb's own token, or a name registered for it.
        if let event, event != verb.rawValue, !(recordedEventNames[verb]?.contains(event) ?? false) {
            return .failure(.unregisteredEventName(verb: verb.rawValue, event: event))
        }

        // 1. Vocabulary + value gate: each written slot must be declared
        //    exactly, and its value must be in-range and (if enumerated)
        //    legal. Width is enforced by `admits`; an over-wide value is
        //    rejected, never silently truncated.
        for w in writes {
            guard let declared = vocabulary.slot(for: w.slot) else {
                return .failure(.undeclaredField(label: w.slot.label))
            }
            guard declared.admits(value: w.value) else {
                return .failure(.illegalValue(label: declared.label, value: w.value))
            }
        }

        // 2. Read-modify-write: start from prior (or zero), write only the
        //    addressed slots, preserve everything else.
        let base = prior ?? BitmapFields(adjective: 0, operational: 0, provenance: 0)
        var adjective = Int64(bitPattern: base.adjective)
        var operational = Int64(bitPattern: base.operational)
        var provenance = Int64(bitPattern: base.provenance)
        for w in writes {
            switch w.slot.column {
            case .adjective:
                adjective = BitField.writeField(w.value, into: adjective, shift: w.slot.shift, width: w.slot.width)
            case .operational:
                operational = BitField.writeField(w.value, into: operational, shift: w.slot.shift, width: w.slot.width)
            case .provenance:
                provenance = BitField.writeField(w.value, into: provenance, shift: w.slot.shift, width: w.slot.width)
            }
        }

        // 3. Basis gate. State is verb-driven: the state the write encodes
        //    must be exactly what `verb` produces, so a write cannot move a
        //    row to a state its verb did not authorize.
        //    An undeclared prior state raw decodes to .rejected: fail closed.
        //    Rejected admits only tombstone, so a corrupt prior cannot be
        //    promoted or mutated, but can still be tombstoned.
        let priorState = RowState(rawValue: UInt8(BitField.extractField(
            Int64(bitPattern: base.adjective), shift: 0, width: 6))) ?? .rejected
        let merged = BitmapFields(adjective: UInt64(bitPattern: adjective),
                                  operational: UInt64(bitPattern: operational),
                                  provenance: UInt64(bitPattern: provenance))
        let writtenState = RowState(rawValue: UInt8(BitField.extractField(adjective, shift: 0, width: 6)))
        if prior == nil {
            // Capture: no prior to transition from. Require the capture verb
            // and a legal initial state, then check forbidden combinations.
            guard verb == .capture, let ws = writtenState, ws == .active || ws == .pending else {
                return .failure(.stateInconsistentWithVerb(verb: verb.rawValue))
            }
            do { try ForbiddenCombinations.check(state: ws, fields: merged) }
            catch { return .failure(.basisViolation(error)) }
        } else {
            // Mutation: the verb's transition gives the only legal next state
            // (legality + forbidden combinations via validate); the written
            // state must equal it.
            let next: RowState
            do { next = try RowStateAutomaton.validate(from: priorState, on: verb, targetingFields: merged) }
            catch { return .failure(.basisViolation(error)) }
            guard writtenState == next else {
                return .failure(.stateInconsistentWithVerb(verb: verb.rawValue))
            }
        }

        // 4. Deterministic content-ID over the wire fields, including the
        //    recorded verb name. Identical logical events compute the same ID
        //    across configurations, so the G-Set deduplicates and
        //    federation peers converge regardless of vocabulary
        //    (Appendix C: name-keyed identity).
        let recordedVerb = event ?? verb.rawValue
        let eventID = contentID(estateUuid: estateUuid, rowId: rowId, hlc: hlc,
                                verb: recordedVerb,
                                after: (adjective, operational, provenance),
                                afterAnchor: afterLatticeAnchor)

        let admitted = AuditEvent(
            eventID: eventID,
            estateUuid: estateUuid,
            rowId: rowId,
            hlc: hlc,
            verb: recordedVerb,
            beforeBitmaps: prior.map { (Int64(bitPattern: $0.adjective),
                                        Int64(bitPattern: $0.operational),
                                        Int64(bitPattern: $0.provenance)) },
            afterBitmaps: (adjective, operational, provenance),
            beforeLatticeAnchor: priorLatticeAnchor,
            afterLatticeAnchor: afterLatticeAnchor,
            actor: actor,
            reason: reason)
        return .success(admitted)
    }
}
