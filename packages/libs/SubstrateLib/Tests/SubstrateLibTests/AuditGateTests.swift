import Foundation
import Testing
@testable import SubstrateLib
import SubstrateML
import SubstrateKernel
import SubstrateTypes

/// The write gate + vocabulary freeze: the properties that make
/// corruption unrepresentable through the interface.
@Suite("AuditGate write gate + vocabulary freeze")
struct AuditGateTests {

    private let estate = UUID()
    private let row = UUID()
    private let anchor = LatticeAnchor(udcCode: 1, qidPointer: 0)

    // A consumer field: capture channel at operational bits 0-3,
    // legal values 0...5 only.
    private let channel = FieldSlot(column: .operational, shift: 0, width: 4,
                                    label: "captureChannel", legalValues: [0,1,2,3,4,5])

    private func vocab(_ union: Set<FieldSlot> = []) -> Vocabulary {
        guard case .success(let v) = VocabularyValidator.freeze(union: union) else {
            fatalError("test vocab failed to freeze")
        }
        return v
    }

    private func hlc(_ p: Int64) -> HLC { HLC(physicalTime: p, logicalCount: 0, nodeID: 0) }

    // MARK: write gate

    @Test func testNoClobber() {
        let priorAdj = BitField.writeField(3, into: 0, shift: 18, width: 6) // trust=3
        let prior = BitmapFields(adjective: UInt64(bitPattern: priorAdj), operational: 0xFF, provenance: 0)
        let r = AuditGate.admit(estateUuid: estate, rowId: row, nounType: .drawer, verb: .mutate,
            prior: prior, priorLatticeAnchor: anchor, writes: [FieldWrite(slot: channel, value: 5)],
            afterLatticeAnchor: anchor, vocabulary: vocab([channel]), hlc: hlc(1), actor: "t", event: nil, reason: nil)
        guard case .success(let ev) = r else { Issue.record("expected admit"); return }
        #expect((ev.afterBitmaps.adjective >> 18) & 0x3F == 3)   // trust preserved
        #expect(ev.afterBitmaps.operational & 0xF == 5)          // channel written
        #expect((ev.afterBitmaps.operational >> 4) & 0xF == 0xF) // neighbor bits preserved
        #expect(ev.verb == "mutate")
    }

    @Test func testUndeclaredFieldRejected() {
        let bogus = FieldSlot(column: .provenance, shift: 0, width: 4, label: "undeclared")
        let r = AuditGate.admit(estateUuid: estate, rowId: row, nounType: .drawer, verb: .mutate,
            prior: nil, priorLatticeAnchor: nil, writes: [FieldWrite(slot: bogus, value: 1)],
            afterLatticeAnchor: anchor, vocabulary: vocab([channel]), hlc: hlc(1), actor: "t", event: nil, reason: nil)
        guard case .failure(.undeclaredField(let l)) = r else { Issue.record("expected undeclaredField"); return }
        #expect(l == "undeclared")
    }

    @Test func testIllegalValueRejected() {
        // 7 is not in the channel's legal set {0..5}, though it fits 4 bits.
        let r = AuditGate.admit(estateUuid: estate, rowId: row, nounType: .drawer, verb: .mutate,
            prior: nil, priorLatticeAnchor: nil, writes: [FieldWrite(slot: channel, value: 7)],
            afterLatticeAnchor: anchor, vocabulary: vocab([channel]), hlc: hlc(1), actor: "t", event: nil, reason: nil)
        guard case .failure(.illegalValue(_, let v)) = r else { Issue.record("expected illegalValue"); return }
        #expect(v == 7)
    }

    @Test func testOverWidthValueRejectedNotTruncated() {
        // 20 does not fit a 4-bit field (cap 16). Must reject, not mask to 4.
        let wide = FieldSlot(column: .operational, shift: 0, width: 4, label: "wide") // no enum ⇒ width-only
        let r = AuditGate.admit(estateUuid: estate, rowId: row, nounType: .drawer, verb: .mutate,
            prior: nil, priorLatticeAnchor: nil, writes: [FieldWrite(slot: wide, value: 20)],
            afterLatticeAnchor: anchor, vocabulary: vocab([wide]), hlc: hlc(1), actor: "t", event: nil, reason: nil)
        guard case .failure(.illegalValue(_, let v)) = r else { Issue.record("expected illegalValue (no truncation)"); return }
        #expect(v == 20)
    }

    @Test func testIllegalTransitionRejected() {
        let priorAdj = BitField.writeField(Int64(RowState.tombstoned.rawValue), into: 0, shift: 0, width: 6)
        let prior = BitmapFields(adjective: UInt64(bitPattern: priorAdj), operational: 0, provenance: 0)
        let stateSlot = FieldSlot(column: .adjective, shift: 0, width: 6, label: "state")
        let r = AuditGate.admit(estateUuid: estate, rowId: row, nounType: .drawer, verb: .mutate,
            prior: prior, priorLatticeAnchor: anchor,
            writes: [FieldWrite(slot: stateSlot, value: Int64(RowState.active.rawValue))],
            afterLatticeAnchor: anchor, vocabulary: vocab(), hlc: hlc(1), actor: "t", event: nil, reason: nil)
        guard case .failure(.basisViolation) = r else { Issue.record("expected basisViolation"); return }
    }

    @Test func testContentIDDeterministicAndStable() {
        let mk = { AuditGate.admit(estateUuid: self.estate, rowId: self.row, nounType: .drawer, verb: .capture,
            prior: nil, priorLatticeAnchor: nil, writes: [FieldWrite(slot: self.channel, value: 2)],
            afterLatticeAnchor: self.anchor, vocabulary: self.vocab([self.channel]), hlc: self.hlc(7), actor: "t", event: nil, reason: nil) }
        guard case .success(let a) = mk(), case .success(let b) = mk() else { Issue.record("expected admit"); return }
        #expect(a.eventID == b.eventID)  // same logical event ⇒ same ID (idempotence)
    }

    @Test func testContentIDChangesWithPayload() {
        let mk = { (v: Int64) in AuditGate.admit(estateUuid: self.estate, rowId: self.row, nounType: .drawer, verb: .capture,
            prior: nil, priorLatticeAnchor: nil, writes: [FieldWrite(slot: self.channel, value: v)],
            afterLatticeAnchor: self.anchor, vocabulary: self.vocab([self.channel]), hlc: self.hlc(7), actor: "t", event: nil, reason: nil) }
        guard case .success(let a) = mk(2), case .success(let b) = mk(3) else { Issue.record("expected admit"); return }
        #expect(a.eventID != b.eventID)
    }

    @Test func testContentIDCoversHLCNodeAndLogicalCount() {
        let estate = UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1))
        let row = UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2))
        let base = AuditGate.contentID(estateUuid: estate, rowId: row,
            hlc: HLC(physicalTime: 7, logicalCount: 0, nodeID: 0), verb: "mutate",
            after: (0, 2, 0), afterAnchor: anchor)
        let node = AuditGate.contentID(estateUuid: estate, rowId: row,
            hlc: HLC(physicalTime: 7, logicalCount: 0, nodeID: 1), verb: "mutate",
            after: (0, 2, 0), afterAnchor: anchor)
        let logical = AuditGate.contentID(estateUuid: estate, rowId: row,
            hlc: HLC(physicalTime: 7, logicalCount: 1, nodeID: 0), verb: "mutate",
            after: (0, 2, 0), afterAnchor: anchor)
        #expect(base != node)
        #expect(base != logical)
    }

    // MARK: vocabulary freeze

    @Test func testFreezeAcceptsCleanUnion() {
        guard case .success = VocabularyValidator.freeze(union: [channel]) else {
            Issue.record("clean union should freeze"); return
        }
    }
    // Pinned content-ID vector; the id must stay byte-identical.
    @Test func testContentIDSharedVector() {
        func uuid(_ low: UInt8) -> UUID {
            UUID(uuid: (0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,low))
        }
        let id = AuditGate.contentID(
            estateUuid: uuid(1), rowId: uuid(2), hlc: hlc(7), verb: "mutate",
            after: (0, 2, 0), afterAnchor: LatticeAnchor(udcCode: 1, qidPointer: 0))
        let hex = withUnsafeBytes(of: id.uuid) { $0.map { String(format: "%02x", $0) }.joined() }
        #expect(hex == "eba1f4509f84abe2a472d99fb621334b")
    }
    // The recorded event name and the reason:
    // the event records the name and reason given, the content ID is over the
    // recorded name, and the state check still follows `verb`.
    @Test func testEventNameAndReasonAreRecorded() throws {
        let stateSlot = FieldSlot(column: .adjective, shift: 0, width: 6, label: "state")
        let accepted = BitmapFields(adjective: UInt64(RowState.accepted.rawValue), operational: 0, provenance: 0)
        func contest(_ event: String?, _ reason: String?, from prior: BitmapFields) -> Result<AuditEvent, GateViolation> {
            AuditGate.admit(estateUuid: estate, rowId: row, nounType: .kgFact, verb: .contest,
                prior: prior, priorLatticeAnchor: anchor,
                writes: [FieldWrite(slot: stateSlot, value: Int64(RowState.contested.rawValue))],
                afterLatticeAnchor: anchor, vocabulary: vocab(), hlc: hlc(3), actor: "t",
                event: event, reason: reason)
        }
        let named = try contest("contestFromSourceRegrade", "why", from: accepted).get()
        #expect(named.verb == "contestFromSourceRegrade" && named.reason == "why")
        #expect(named.eventID == AuditGate.contentID(estateUuid: estate, rowId: row, hlc: hlc(3),
            verb: "contestFromSourceRegrade", after: named.afterBitmaps, afterAnchor: anchor))
        // Defaults: the verb's own token, no reason, the ID over that token.
        let plain = try contest(nil, nil, from: accepted).get()
        #expect(plain.verb == "contest" && plain.reason == nil)
        #expect(plain.eventID == AuditGate.contentID(estateUuid: estate, rowId: row, hlc: hlc(3),
            verb: "contest", after: plain.afterBitmaps, afterAnchor: anchor))
        #expect(plain.eventID != named.eventID)
        // The reason is not part of the ID.
        #expect(try contest("contestFromSourceRegrade", nil, from: accepted).get().eventID == named.eventID)
        // A name does not widen the table: an edge `verb` refuses stays refused.
        let tombstoned = BitmapFields(adjective: UInt64(RowState.tombstoned.rawValue), operational: 0, provenance: 0)
        guard case .failure(.basisViolation) = contest("contestFromSourceRegrade", nil, from: tombstoned) else {
            Issue.record("expected basisViolation"); return
        }
    }

    // A recorded name must be registered for the verb the gate checked
    // (`AuditGate.recordedEventNames`): a name that relabels a transition is
    // refused, so a plain mutate cannot be recorded as a demotion, an expunge
    // or a grant. The table holds two entries: `contest` records
    // `contestFromSourceRegrade`, and `mutate` records `regradeFromSource`.
    // A registered name is refused under any verb it is not registered for;
    // the loop below checks `contestFromSourceRegrade` under `mutate`.
    @Test func testAnUnregisteredEventNameIsRefused() {
        // Pins the table: exactly these two verb-to-name entries.
        #expect(AuditGate.recordedEventNames == [.contest: ["contestFromSourceRegrade"], .mutate: ["regradeFromSource"]])
        let stateSlot = FieldSlot(column: .adjective, shift: 0, width: 6, label: "state")
        let active = BitmapFields(adjective: 0, operational: 0, provenance: 0)
        for name in ["contestFromSourceRegrade", "tombstone", "grantIssued", "mutate2"] {
            let r = AuditGate.admit(estateUuid: estate, rowId: row, nounType: .drawer, verb: .mutate,
                prior: active, priorLatticeAnchor: anchor, writes: [], afterLatticeAnchor: anchor,
                vocabulary: vocab(), hlc: hlc(1), actor: "t", event: name, reason: nil)
            guard case .failure(.unregisteredEventName(let verb, let event)) = r else {
                Issue.record("expected unregisteredEventName for \(name)"); continue
            }
            #expect(verb == "mutate" && event == name)
        }
        let accepted = BitmapFields(adjective: UInt64(RowState.accepted.rawValue), operational: 0, provenance: 0)
        let r = AuditGate.admit(estateUuid: estate, rowId: row, nounType: .kgFact, verb: .contest,
            prior: accepted, priorLatticeAnchor: anchor,
            writes: [FieldWrite(slot: stateSlot, value: Int64(RowState.contested.rawValue))],
            afterLatticeAnchor: anchor, vocabulary: vocab(), hlc: hlc(1), actor: "t", event: "anything", reason: nil)
        guard case .failure(.unregisteredEventName) = r else { Issue.record("expected unregisteredEventName"); return }
        // The verb's own token is always admitted as a name.
        let own = AuditGate.admit(estateUuid: estate, rowId: row, nounType: .drawer, verb: .mutate,
            prior: active, priorLatticeAnchor: anchor, writes: [], afterLatticeAnchor: anchor,
            vocabulary: vocab(), hlc: hlc(1), actor: "t", event: "mutate", reason: nil)
        #expect((try? own.get())?.verb == "mutate")
        #expect(GateViolation.unregisteredEventName(verb: "mutate", event: "tombstone").description
                == "event name 'tombstone' is not registered for verb 'mutate'")
    }

    // The source re-grade name registered for `mutate`. A mutate on an active
    // row may record it; the content ID is over the recorded name, so the event
    // differs from the same mutate recorded under its own token. On a tombstoned
    // row the same name is refused by the transition check, not the name check.
    @Test func testAMutateMayRecordRegradeFromSource() {
        let active = BitmapFields(adjective: 0, operational: 0, provenance: 0)
        func mutateWith(event: String?, from prior: BitmapFields) -> Result<AuditEvent, GateViolation> {
            AuditGate.admit(estateUuid: estate, rowId: row, nounType: .kgFact, verb: .mutate,
                prior: prior, priorLatticeAnchor: anchor, writes: [], afterLatticeAnchor: anchor,
                vocabulary: vocab(), hlc: hlc(1), actor: "t", event: event, reason: nil)
        }
        // (a) Active prior: admitted, recorded under the registered name.
        guard case .success(let ev) = mutateWith(event: "regradeFromSource", from: active) else {
            Issue.record("expected admit for mutate recording regradeFromSource"); return
        }
        #expect(ev.verb == "regradeFromSource")
        #expect(ev.eventID == AuditGate.contentID(estateUuid: estate, rowId: row, hlc: hlc(1),
            verb: "regradeFromSource", after: ev.afterBitmaps, afterAnchor: anchor))
        // The same mutate under its own token has a different content ID.
        guard case .success(let plain) = mutateWith(event: nil, from: active) else {
            Issue.record("expected admit for plain mutate"); return
        }
        #expect(plain.verb == "mutate")
        #expect(plain.eventID != ev.eventID)
        // (b) Tombstoned prior: the name does not bypass the automaton; tombstoned has no mutate edge.
        let tombstoned = BitmapFields(adjective: UInt64(RowState.tombstoned.rawValue), operational: 0, provenance: 0)
        guard case .failure(.basisViolation(let error)) = mutateWith(event: "regradeFromSource", from: tombstoned) else {
            Issue.record("expected basisViolation for regradeFromSource on a tombstoned row"); return
        }
        let typed = error as? RowStateError
        #expect(typed == RowStateError.illegalTransition(.tombstoned, .mutate))
    }

    // `regradeFromSource` is registered for `mutate` only. Under `contest` (which
    // registers `contestFromSourceRegrade`) and under `tombstone` (which registers
    // no name) it is refused by the name check before any transition is read.
    @Test func testRegradeFromSourceIsRefusedUnderOtherVerbs() {
        let stateSlot = FieldSlot(column: .adjective, shift: 0, width: 6, label: "state")
        let accepted = BitmapFields(adjective: UInt64(RowState.accepted.rawValue), operational: 0, provenance: 0)
        let contested = AuditGate.admit(estateUuid: estate, rowId: row, nounType: .kgFact, verb: .contest,
            prior: accepted, priorLatticeAnchor: anchor,
            writes: [FieldWrite(slot: stateSlot, value: Int64(RowState.contested.rawValue))],
            afterLatticeAnchor: anchor, vocabulary: vocab(), hlc: hlc(1), actor: "t",
            event: "regradeFromSource", reason: nil)
        guard case .failure(.unregisteredEventName(let verb, let event)) = contested else {
            Issue.record("expected unregisteredEventName under contest"); return
        }
        #expect(verb == "contest" && event == "regradeFromSource")
        let active = BitmapFields(adjective: 0, operational: 0, provenance: 0)
        let tombstone = AuditGate.admit(estateUuid: estate, rowId: row, nounType: .drawer, verb: .tombstone,
            prior: active, priorLatticeAnchor: anchor, writes: [], afterLatticeAnchor: anchor,
            vocabulary: vocab(), hlc: hlc(1), actor: "t", event: "regradeFromSource", reason: nil)
        guard case .failure(.unregisteredEventName(let tombVerb, let tombEvent)) = tombstone else {
            Issue.record("expected unregisteredEventName under tombstone"); return
        }
        #expect(tombVerb == "tombstone" && tombEvent == "regradeFromSource")
    }

    // State cannot be moved to a state the verb did not authorize.
    @Test func testStateInconsistentWithVerbRejected() {
        let prior = BitmapFields(adjective: 0, operational: 0, provenance: 0) // state=active
        let stateSlot = FieldSlot(column: .adjective, shift: 0, width: 6, label: "state")
        // write state=accepted(3) but verb=mutate (active->active). Inconsistent.
        let r = AuditGate.admit(estateUuid: estate, rowId: row, nounType: .drawer, verb: .mutate,
            prior: prior, priorLatticeAnchor: anchor,
            writes: [FieldWrite(slot: stateSlot, value: Int64(RowState.accepted.rawValue))],
            afterLatticeAnchor: anchor, vocabulary: vocab(), hlc: hlc(1), actor: "t", event: nil, reason: nil)
        guard case .failure(.stateInconsistentWithVerb) = r else {
            Issue.record("expected stateInconsistentWithVerb"); return
        }
    }

    // A basis value field refuses a non-enumerated value (sensitivity=7).
    @Test func testBasisValueRejected() {
        let prior = BitmapFields(adjective: 0, operational: 0, provenance: 0)
        let sens = FieldSlot(column: .adjective, shift: 6, width: 6, label: "sensitivity")
        let r = AuditGate.admit(estateUuid: estate, rowId: row, nounType: .drawer, verb: .mutate,
            prior: prior, priorLatticeAnchor: anchor, writes: [FieldWrite(slot: sens, value: 7)],
            afterLatticeAnchor: anchor, vocabulary: vocab(), hlc: hlc(1), actor: "t", event: nil, reason: nil)
        guard case .failure(.illegalValue(let l, 7)) = r else { Issue.record("expected illegalValue"); return }
        #expect(l == "sensitivity")
    }

    // Capture must use the capture verb; a mutation verb on a fresh row is refused.
    @Test func testCaptureRequiresCaptureVerb() {
        let r = AuditGate.admit(estateUuid: estate, rowId: row, nounType: .drawer, verb: .mutate,
            prior: nil, priorLatticeAnchor: nil, writes: [FieldWrite(slot: channel, value: 1)],
            afterLatticeAnchor: anchor, vocabulary: vocab([channel]), hlc: hlc(1), actor: "t", event: nil, reason: nil)
        guard case .failure(.stateInconsistentWithVerb) = r else {
            Issue.record("expected stateInconsistentWithVerb for non-capture verb on fresh row"); return
        }
    }
    // enforces it, so the gate refuses it on any write.
    @Test func testI22SecretCannotBeExportableViaGate() {
        // build a prior that's active/normal, then write sensitivity=secret
        // AND exportability=public via the gate → basis violation.
        let prior = BitmapFields(adjective: 0, operational: 0, provenance: 0)
        let sens = FieldSlot(column: .adjective, shift: 6, width: 6, label: "sensitivity")
        let exp = FieldSlot(column: .adjective, shift: 12, width: 6, label: "exportability")
        let r = AuditGate.admit(estateUuid: estate, rowId: row, nounType: .drawer, verb: .mutate,
            prior: prior, priorLatticeAnchor: anchor,
            writes: [FieldWrite(slot: sens, value: 48), FieldWrite(slot: exp, value: 32)],
            afterLatticeAnchor: anchor, vocabulary: vocab(), hlc: hlc(1), actor: "t", event: nil, reason: nil)
        guard case .failure(.basisViolation) = r else {
            Issue.record("expected I-22 basisViolation for secret+exportable"); return
        }
    }

    // MARK: - undeclared prior state
    //
    // The gate decodes the prior state from the prior adjective bitmap. A raw
    // no RowState declares (7) must decode as .rejected, so the verb's
    // transition from rejected is what decides the write. Decoding it as
    // .active instead would let a write move the row as if it were active.

    /// A prior snapshot whose state field holds `stateRaw`, which may be an
    /// undeclared raw. Trust is canonical (3), so S-1 never decides these cases.
    private func priorWithStateRaw(_ stateRaw: Int64) -> BitmapFields {
        var adj = BitField.writeField(stateRaw, into: 0, shift: 0, width: 6)
        adj = BitField.writeField(3, into: adj, shift: 18, width: 6)  // trust=canonical
        return BitmapFields(adjective: UInt64(bitPattern: adj), operational: 0, provenance: 0)
    }

    private var stateSlot: FieldSlot {
        FieldSlot(column: .adjective, shift: 0, width: 6, label: "state")
    }

    @Test func testUndeclaredPriorStateIsRejectedForPromote() {
        // rejected has no promote edge. Decoding raw 7 as .active would admit
        // active --promote--> accepted, so this refusal pins the decode.
        let r = AuditGate.admit(estateUuid: estate, rowId: row, nounType: .drawer, verb: .promote,
            prior: priorWithStateRaw(7), priorLatticeAnchor: anchor,
            writes: [FieldWrite(slot: stateSlot, value: Int64(RowState.accepted.rawValue))],
            afterLatticeAnchor: anchor, vocabulary: vocab(), hlc: hlc(1), actor: "t", event: nil, reason: nil)
        guard case .failure(.basisViolation(let error)) = r else {
            Issue.record("expected basisViolation, got \(r)"); return
        }
        let typed = error as? RowStateError
        #expect(typed == RowStateError.illegalTransition(.rejected, .promote))
    }

    @Test func testUndeclaredPriorStateIsRejectedForMutate() {
        // rejected has no mutate edge. Decoding raw 7 as .active would admit
        // active --mutate--> active with the write setting state 0.
        let r = AuditGate.admit(estateUuid: estate, rowId: row, nounType: .drawer, verb: .mutate,
            prior: priorWithStateRaw(7), priorLatticeAnchor: anchor,
            writes: [FieldWrite(slot: stateSlot, value: Int64(RowState.active.rawValue))],
            afterLatticeAnchor: anchor, vocabulary: vocab(), hlc: hlc(1), actor: "t", event: nil, reason: nil)
        guard case .failure(.basisViolation(let error)) = r else {
            Issue.record("expected basisViolation, got \(r)"); return
        }
        let typed = error as? RowStateError
        #expect(typed == RowStateError.illegalTransition(.rejected, .mutate))
    }

    @Test func testUndeclaredPriorStateStillAllowsTombstone() {
        // Control: rejected --tombstone--> tombstoned is legal, so an undeclared
        // prior state decoded as .rejected still admits that one move.
        let r = AuditGate.admit(estateUuid: estate, rowId: row, nounType: .drawer, verb: .tombstone,
            prior: priorWithStateRaw(7), priorLatticeAnchor: anchor,
            writes: [FieldWrite(slot: stateSlot, value: Int64(RowState.tombstoned.rawValue))],
            afterLatticeAnchor: anchor, vocabulary: vocab(), hlc: hlc(1), actor: "t", event: nil, reason: nil)
        guard case .success(let ev) = r else {
            Issue.record("expected admit, got \(r)"); return
        }
        #expect(ev.verb == "tombstone")
        #expect(ev.afterBitmaps.adjective & 0x3F == Int64(RowState.tombstoned.rawValue))
    }
}
