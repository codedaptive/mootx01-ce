// VerbsParityVectorTests.swift
//
// Cross-port parity vectors for the substrate verb surface
// (cookbook § 10; SUBSTRATELIB_SPEC § 7 verb vectors and the § 8
// determinism invariant).
//
// These vectors are mirrored inline, identically, in
// rust/tests/verbs_parity_vectors.rs; keep them in step. A vector
// changed here and not there (or the reverse) is a conformance gap
// between the two ports, not a stylistic difference.
//
// Vector set B — deterministic row-id sequence.
//
//   Row ids are not random. Both ports must mint the same ids: allocRowId
//   (Sources/SubstrateLib/Verbs.swift) and alloc_row_id (rust/src/verbs/substrate/substrate_impl.rs) agree.
//
//     id = estate UUID bytes 0-7 (the high 64 bits)
//          followed by a UInt64 counter, BIG-ENDIAN, in bytes 8-15.
//
//   Big-endian because the Rust `RowId(u128)` is big-endian on the
//   wire; a little-endian counter would put the first increment in
//   byte 8 (`...-0100-000000000000`) and is rejected by every
//   expected value below.
//
//   The counter starts at 0 and is consumed ONLY by a capture that
//   succeeds. `propose`, `learn` and `associate` route through
//   `capture`, so they consume it too. A capture rejected for a null
//   lattice anchor or a forbidden state combination, and verbs that
//   do not mint a row (`withdraw`), leave the counter where it was.
//   The low 64 bits of the estate UUID never reach the id.
//
//   Because the audit event ID is a content hash that includes the
//   row id (AuditGate.contentID), deterministic row ids make the
//   event ids deterministic too: two substrates on the same estate
//   and HLC that see the same verb sequence converge on the same
//   ids and the same audit log.
//
// Characterization — mutate with an unchanged state is refused by the
//   § 10 verb table (RowStateAutomaton): no verb maps a state to
//   itself, so such a mutate must fail without touching the row or
//   the audit log.
//
// Vector set A, the accept path, mirrored from
// rust/tests/verbs_parity_vectors.rs (the vectors are at the end of this file):
//   automated_confirm and actuator_confirm into accepted at imported trust
//     are refused by S-1 (testAutomatedAndActuatorConfirmImportedTrustRejected);
//   reject into rejected is legal at any trust (testRejectToRejectedIsLegalAnyTrust);
//   confirm out of rejected is refused by the § 10 verb table, S-16
//     (testRejectedConfirmIsRefusedByTheVerbTable); Rust name:
//     rejected_confirm_is_refused_by_the_verb_table.
//   mutate to an undeclared state raw is refused, not decoded as active
//     (testMutateWithUndeclaredStateRawIsRefused); Rust mirror:
//     mutate_with_undeclared_state_raw_is_refused in rust/tests/verbs_parity_vectors.rs.
// The confirm boundary vectors (S-1 trust and S-4 sensitivity) live in
// VerbsTests.swift as testAccepted*, mirroring the Rust accepted_* vectors.

import Foundation
import Testing
@testable import SubstrateLib
import SubstrateKernel
import SubstrateTypes

@Suite("Substrate verbs: cross-port parity vectors (set B)")
struct VerbsParityVectorTests {

    // MARK: - Fixtures

    /// Estate A of vector set B. Its high 64 bits are the id prefix.
    private static let estateA = "12345678-9ABC-DEF0-0000-000000000000"

    /// Estate B of vector set B. The low 64 bits are all ones so that
    /// any leak of them into the row id is visible.
    private static let estateB = "ABCDEF01-2345-6789-FFFF-FFFFFFFFFFFF"

    private func substrate(estate: String) -> Substrate {
        Substrate(estateUuid: UUID(uuidString: estate)!,
                  hlc: HLC(physicalTime: 0, logicalCount: 0, nodeID: 1))
    }

    private let dummyFP = Fingerprint256.zero

    /// Non-null anchor: capture rejects the all-zero anchor.
    private func anchor() -> LatticeAnchor {
        LatticeAnchor(udcCode: 0x0a0a_0000_0000_0000, qidPointer: 0x1234)
    }

    /// A placeholder row id for steps whose input row failed to
    /// capture. `associate` discards its endpoints; `withdraw` of this
    /// id reports `.rowNotFound`, which the sequence then records as
    /// a failed step instead of trapping.
    private let absentRow = UUID(uuidString: "00000000-0000-0000-0000-000000000000")!

    private func uuid(_ string: String) -> UUID { UUID(uuidString: string)! }

    // MARK: - The fixed verb sequence

    /// The result of one step: the minted row id, a verb failure, or a
    /// success that carries no id (`withdraw`).
    ///
    /// `forbiddenCombination` drops the error's message payload: the
    /// message text is owned by `ForbiddenCombinations` and is not part
    /// of the cross-port vector, which pins the error case only.
    private enum StepOutcome: Equatable {
        case id(UUID)
        case failure(SubstrateError)
        case forbiddenCombination
        case done
    }

    /// One step's outcome plus the substrate's size after it ran.
    private struct StepRecord {
        let outcome: StepOutcome
        let auditCount: Int
        let rowCount: Int
    }

    private func outcome(_ result: Result<UUID, SubstrateError>) -> StepOutcome {
        switch result {
        case .success(let id): return .id(id)
        case .failure(let error): return outcome(error)
        }
    }

    private func outcome(_ result: Result<(), SubstrateError>) -> StepOutcome {
        switch result {
        case .success: return .done
        case .failure(let error): return outcome(error)
        }
    }

    private func outcome(_ error: SubstrateError) -> StepOutcome {
        if case .forbiddenStateCombination = error { return .forbiddenCombination }
        return .failure(error)
    }

    /// Runs the vector-set-B sequence on `s` and records every step.
    ///
    ///   1 capture  .drawer, adjective 0
    ///   2 propose  adjective 1
    ///   3 capture  .drawer with a null lattice anchor
    ///   4 capture  .drawer, adjective (48<<6)|(32<<12)
    ///              (sensitivity secret with exportability public)
    ///   5 learn    adjective 0
    ///   6 associate(rowA: step 1's id, rowB: step 2's id), adjective 0
    ///   7 withdraw step 1's row
    ///   8 capture  .drawer, adjective 0
    private func runFixedSequence(on s: inout Substrate) -> [StepRecord] {
        var records: [StepRecord] = []
        var minted: [UUID] = []

        /// Records a step that may mint an id and remembers the id.
        func record(_ result: Result<UUID, SubstrateError>) {
            if case .success(let id) = result { minted.append(id) }
            records.append(StepRecord(outcome: outcome(result),
                                      auditCount: s.auditEvents.count,
                                      rowCount: s.rows.count))
        }

        // 1
        record(s.capture(
            nounType: .drawer, adjectiveBitmap: 0, operationalBitmap: 0,
            provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP,
            actor: "seq"))
        let row1 = minted.first ?? absentRow

        // 2
        record(s.propose(
            adjectiveBitmap: 1, operationalBitmap: 0, provenanceBitmap: 0,
            latticeAnchor: anchor(), fingerprint: dummyFP, actor: "seq"))
        let row2 = minted.count > 1 ? minted[1] : absentRow

        // 3: null anchor, rejected before any id is allocated.
        record(s.capture(
            nounType: .drawer, adjectiveBitmap: 0, operationalBitmap: 0,
            provenanceBitmap: 0,
            latticeAnchor: LatticeAnchor(udcCode: 0, qidPointer: 0),
            fingerprint: dummyFP, actor: "seq"))

        // 4: forbidden combination, rejected before any id is allocated.
        record(s.capture(
            nounType: .drawer, adjectiveBitmap: (48 << 6) | (32 << 12),
            operationalBitmap: 0, provenanceBitmap: 0,
            latticeAnchor: anchor(), fingerprint: dummyFP, actor: "seq"))

        // 5
        record(s.learn(
            adjectiveBitmap: 0, operationalBitmap: 0, provenanceBitmap: 0,
            latticeAnchor: anchor(), fingerprint: dummyFP, actor: "seq"))

        // 6
        record(s.associate(
            rowA: row1, rowB: row2, signalSourcesBitset: 0, weight: 1.0,
            adjectiveBitmap: 0, operationalBitmap: 0, provenanceBitmap: 0,
            latticeAnchor: anchor(), fingerprint: dummyFP, actor: "seq"))

        // 7: withdraw mints no row, so it records no id.
        let withdrawn = s.withdraw(rowId: row1, actor: "seq")
        records.append(StepRecord(outcome: outcome(withdrawn),
                                  auditCount: s.auditEvents.count,
                                  rowCount: s.rows.count))

        // 8
        record(s.capture(
            nounType: .drawer, adjectiveBitmap: 0, operationalBitmap: 0,
            provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP,
            actor: "seq"))

        return records
    }

    // MARK: - Estate A: the fixed sequence

    @Test func testEstateARowIdSequenceIsDeterministic() {
        var s = substrate(estate: Self.estateA)
        let records = runFixedSequence(on: &s)

        // Expected id for the n-th successful row mint is the estate's
        // high 64 bits followed by n as a big-endian UInt64.
        let id0 = uuid("12345678-9ABC-DEF0-0000-000000000000")
        let id1 = uuid("12345678-9ABC-DEF0-0000-000000000001")
        let id2 = uuid("12345678-9ABC-DEF0-0000-000000000002")
        let id3 = uuid("12345678-9ABC-DEF0-0000-000000000003")
        let id4 = uuid("12345678-9ABC-DEF0-0000-000000000004")

        // (step, expected outcome, audit events after, rows after)
        let expected: [(step: String, outcome: StepOutcome, audit: Int, rows: Int)] = [
            ("1 capture .drawer adj 0",              .id(id0), 1, 1),
            ("2 propose adj 1",                      .id(id1), 2, 2),
            ("3 capture null anchor",                .failure(.missingLatticeAnchor), 2, 2),
            ("4 capture forbidden combination",      .forbiddenCombination, 2, 2),
            ("5 learn adj 0",                        .id(id2), 3, 3),
            ("6 associate adj 0",                    .id(id3), 4, 4),
            ("7 withdraw step 1's row",              .done,    5, 4),
            ("8 capture .drawer adj 0",              .id(id4), 6, 5),
        ]

        #expect(records.count == expected.count)
        for (index, want) in expected.enumerated() where index < records.count {
            let got = records[index]
            #expect(got.outcome == want.outcome, "step \(want.step): outcome")
            #expect(got.auditCount == want.audit, "step \(want.step): audit event count")
            #expect(got.rowCount == want.rows, "step \(want.step): row count")
        }

        // Every successful capture's audit event names the row it
        // created: the event's rowId is the returned id. propose,
        // learn and associate emit the "capture" verb, so the capture
        // events are exactly the five minted rows, in order. Compared
        // against the ids the verbs returned (not the expected ids
        // above) so this pins event-to-row agreement on its own.
        let returnedIds: [UUID] = records.compactMap {
            if case .id(let id) = $0.outcome { return id }
            return nil
        }
        let captureEventRowIds = s.auditEvents.filter { $0.verb == "capture" }.map(\.rowId)
        #expect(returnedIds.count == 5)
        #expect(captureEventRowIds == returnedIds,
                "capture audit events must carry the returned row ids, in mint order")
    }

    // MARK: - Estate B: the low 64 bits of the estate are dropped

    @Test func testEstateBRowIdDropsLow64BitsOfEstate() {
        var s = substrate(estate: Self.estateB)
        let first = s.capture(
            nounType: .drawer, adjectiveBitmap: 0, operationalBitmap: 0,
            provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP,
            actor: "seq")
        let second = s.capture(
            nounType: .drawer, adjectiveBitmap: 0, operationalBitmap: 0,
            provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP,
            actor: "seq")

        // The estate ends FFFF-FFFFFFFFFFFF; none of those bits appear.
        #expect(first == .success(uuid("ABCDEF01-2345-6789-0000-000000000000")))
        #expect(second == .success(uuid("ABCDEF01-2345-6789-0000-000000000001")))
    }

    // MARK: - Two replicas, one sequence

    @Test func testTwoSubstratesOnSameEstateProduceIdenticalIdsAndEventIds() {
        var a = substrate(estate: Self.estateA)
        var b = substrate(estate: Self.estateA)
        let recordsA = runFixedSequence(on: &a)
        let recordsB = runFixedSequence(on: &b)

        // Guard against a vacuous pass: both runs must have produced
        // the full sequence and the six audit events it emits
        // (5 captures + 1 withdraw).
        #expect(recordsA.count == 8)
        #expect(recordsB.count == 8)
        #expect(a.auditEvents.count == 6)
        #expect(b.auditEvents.count == 6)

        for index in 0..<min(recordsA.count, recordsB.count) {
            #expect(recordsA[index].outcome == recordsB[index].outcome,
                    "step \(index + 1): row ids must match across substrates")
        }
        for index in 0..<min(a.auditEvents.count, b.auditEvents.count) {
            let eventA = a.auditEvents[index]
            let eventB = b.auditEvents[index]
            #expect(eventA.rowId == eventB.rowId,
                    "audit event \(index): rowId must match across substrates")
            #expect(eventA.eventID == eventB.eventID,
                    "audit event \(index): content-derived eventID must match across substrates")
        }
    }

    // MARK: - Characterization: mutate to the same state is refused

    @Test func testMutateConfirmOnPendingProposalWithSameStateIsRejected() {
        var s = substrate(estate: Self.estateA)
        guard case .success(let id) = s.propose(
            adjectiveBitmap: 1, operationalBitmap: 0, provenanceBitmap: 0,
            latticeAnchor: anchor(), fingerprint: dummyFP, actor: "agent")
        else { Issue.record("expected propose success"); return }
        #expect(s.rows[id]?.state == .pending)
        let auditBefore = s.auditEvents.count

        // newAdjectiveBitmap 1 decodes to state .pending, the row's
        // current state; (pending, confirm) maps to .accepted only.
        let result = s.mutate(rowId: id, mutationKind: .confirm,
                              newAdjectiveBitmap: 1, actor: "user")

        guard case .failure(let error) = result else {
            Issue.record("expected mutate failure"); return
        }
        #expect(error == .invalidStateTransition(from: .pending, to: .pending,
                                                 verb: "confirm"))
        #expect(s.rows[id]?.state == .pending)
        #expect(s.rows[id]?.adjectiveBitmap == 1)
        #expect(s.auditEvents.count == auditBefore)
    }

    @Test func testMutateContestOnActiveDrawerWithSameStateIsRejected() {
        var s = substrate(estate: Self.estateA)
        guard case .success(let id) = s.capture(
            nounType: .drawer, adjectiveBitmap: 0, operationalBitmap: 0,
            provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP,
            actor: "a")
        else { Issue.record("expected capture success"); return }
        #expect(s.rows[id]?.state == .active)
        let auditBefore = s.auditEvents.count

        // newAdjectiveBitmap 0 decodes to state .active, the row's
        // current state; (active, contest) maps to .contested only.
        let result = s.mutate(rowId: id, mutationKind: .contest,
                              newAdjectiveBitmap: 0, actor: "user")

        guard case .failure(let error) = result else {
            Issue.record("expected mutate failure"); return
        }
        #expect(error == .invalidStateTransition(from: .active, to: .active,
                                                 verb: "contest"))
        #expect(s.rows[id]?.state == .active)
        #expect(s.rows[id]?.adjectiveBitmap == 0)
        #expect(s.auditEvents.count == auditBefore)
    }

    // MARK: - Set A: the accept path (mirrors rust/tests/verbs_parity_vectors.rs)

    /// The fingerprint the Rust Set A fixture uses (`fp()`). The S-1 verdict
    /// never reads it; it is kept identical so the vectors match across ports.
    private let vectorFP = Fingerprint256(block0: 0xcafe_babe, block1: 0xdead_beef,
                                          block2: 0, block3: 0)

    /// Everything a rejected `mutate` must leave untouched, compared as one
    /// value so a failure prints the before and after together. Mirrors the
    /// Rust `RowSnapshot`.
    private struct RowSnapshot: Equatable {
        let state: RowState
        let adjectiveBitmap: Int64
        let operationalBitmap: Int64
        let provenanceBitmap: Int64
        let auditEventsCount: Int
        let rowCountActive: Int64
    }

    private func rowSnapshot(_ s: Substrate, _ id: UUID) -> RowSnapshot {
        guard let row = s.rows[id] else { preconditionFailure("row \(id) must exist") }
        return RowSnapshot(
            state: row.state,
            adjectiveBitmap: row.adjectiveBitmap,
            operationalBitmap: row.operationalBitmap,
            provenanceBitmap: row.provenanceBitmap,
            auditEventsCount: s.auditEvents.count,
            rowCountActive: s.rowCountActive)
    }

    /// S-1 binds every verb that reaches accepted, not only `confirm`. The
    /// check keys on the next state, so `automated_confirm` and
    /// `actuator_confirm` from pending at imported trust are refused too.
    @Test func testAutomatedAndActuatorConfirmImportedTrustRejected() {
        // Pending: trust imported (2 << 18), state bits 1. The refused target
        // keeps the trust bits and sets state bits 3 (accepted).
        let pending: Int64 = (2 << 18) | 1
        let accepted: Int64 = (2 << 18) | 3
        for kind in [Substrate.MutationKind.automatedConfirm, .actuatorConfirm] {
            var s = substrate(estate: Self.estateA)
            guard case .success(let id) = s.capture(
                nounType: .proposal, adjectiveBitmap: pending,
                operationalBitmap: 0, provenanceBitmap: 0,
                latticeAnchor: anchor(), fingerprint: vectorFP, actor: "a")
            else { Issue.record("expected pending capture success"); return }
            let before = rowSnapshot(s, id)

            let result = s.mutate(rowId: id, mutationKind: kind,
                                  newAdjectiveBitmap: accepted, actor: "user")

            guard case .failure(.forbiddenStateCombination(let message)) = result else {
                Issue.record("\(kind): expected forbiddenStateCombination, got \(result)")
                continue
            }
            #expect(message.hasPrefix("S-1:"),
                    "\(kind): the rule id must lead the message, got \(message)")
            #expect(rowSnapshot(s, id) == before,
                    "\(kind): a rejected mutate must leave the row and the audit trail unchanged")
        }
    }

    /// S-1 and S-4 bind only while a row is accepted, so rejecting a pending
    /// proposal at trust verbatim is legal. This is the S-2 positive case:
    /// state bits 32 encode `rejected`.
    @Test func testRejectToRejectedIsLegalAnyTrust() {
        var s = substrate(estate: Self.estateA)
        let upper: Int64 = 0
        guard case .success(let id) = s.capture(
            nounType: .proposal, adjectiveBitmap: upper | 1,
            operationalBitmap: 0, provenanceBitmap: 0,
            latticeAnchor: anchor(), fingerprint: vectorFP, actor: "a")
        else { Issue.record("expected pending capture success"); return }
        let eventsBefore = s.auditEvents.count

        let result = s.mutate(rowId: id, mutationKind: .reject,
                              newAdjectiveBitmap: upper | 32, actor: "user")

        #expect(outcome(result) == .done, "reject to rejected must be legal at any trust")
        #expect(s.rows[id]?.state == .rejected)
        #expect(s.auditEvents.count == eventsBefore + 1)
    }

    /// Confirm out of rejected is refused, and the row and its audit trail are unchanged.
    /// S-16; SUBSTRATELIB_SPEC § 5.2 (the § 10 verb table).
    @Test func testRejectedConfirmIsRefusedByTheVerbTable() {
        var s = substrate(estate: Self.estateA)
        let upper: Int64 = 0
        guard case .success(let id) = s.capture(
            nounType: .proposal, adjectiveBitmap: upper | 1,
            operationalBitmap: 0, provenanceBitmap: 0,
            latticeAnchor: anchor(), fingerprint: vectorFP, actor: "a")
        else { Issue.record("expected pending capture success"); return }
        let rejected = s.mutate(rowId: id, mutationKind: .reject,
                                newAdjectiveBitmap: upper | 32, actor: "user")
        #expect(outcome(rejected) == .done, "reject to rejected must be legal at any trust")
        #expect(s.rows[id]?.state == .rejected)
        let before = rowSnapshot(s, id)

        // Trust canonical (3) with state accepted (3) is a target S-1 and S-4
        // both admit, so without S-16 this confirm would succeed: the verb
        // table is the only check that can refuse it.
        let result = s.mutate(rowId: id, mutationKind: .confirm,
                              newAdjectiveBitmap: (3 << 18) | 3, actor: "user")

        #expect(outcome(result) == .failure(.invalidStateTransition(
            from: .rejected, to: .accepted, verb: "confirm")))
        #expect(rowSnapshot(s, id) == before,
                "a refused mutate must leave the row and the audit trail unchanged")
    }

    // MARK: - Undeclared new state raw is refused, not decoded as active

    /// A mutate whose new adjective bitmap carries a state raw that no RowState
    /// declares (7) is refused as forbiddenStateCombination naming the raw. The
    /// row and the audit trail stay as they were. Decoding the raw as .active
    /// would instead fail as an invalid transition, so this assertion
    /// distinguishes the refusal from a decode.
    @Test func testMutateWithUndeclaredStateRawIsRefused() {
        var s = substrate(estate: Self.estateA)
        // Pending proposal at canonical trust, as in testMutateConfirmPendingToAccepted.
        guard case .success(let id) = s.capture(
            nounType: .proposal, adjectiveBitmap: (3 << 18) | 1,
            operationalBitmap: 0, provenanceBitmap: 0,
            latticeAnchor: anchor(), fingerprint: vectorFP, actor: "a")
        else { Issue.record("expected pending capture success"); return }
        let before = rowSnapshot(s, id)
        let pendingAdjective: Int64 = (3 << 18) | 1

        // The defined state raws are 0-3, 16-19 and 32-33. Raw 7 is none of them.
        let result = s.mutate(rowId: id, mutationKind: .confirm,
                              newAdjectiveBitmap: 7 | (3 << 18), actor: "user")

        guard case .failure(let error) = result else {
            Issue.record("expected mutate failure, got \(result)"); return
        }
        #expect(error == .forbiddenStateCombination("unknown state raw 7"))
        #expect(s.rows[id]?.state == .pending)
        #expect(s.rows[id]?.adjectiveBitmap == pendingAdjective)
        #expect(rowSnapshot(s, id) == before,
                "a refused mutate must leave the row and the audit trail unchanged")
    }
}
