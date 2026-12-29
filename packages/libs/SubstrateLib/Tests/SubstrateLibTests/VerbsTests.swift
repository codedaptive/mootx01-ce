// VerbsTests.swift
//
// Per-type coverage for the substrate verb surface (cookbook § 10),
// the Substrate composition reference in Verbs.swift.
//
//   capture / propose / reanchor / mutate / withdraw / expunge / recall, plus
//   HLC advancement on audit emission and the forbidden-combination
//   gate inside capture. Associate and learn are exercised in
//   VerbsParityVectorTests.swift.
//
// These seven verbs are the subset exercised here. Bit-identical
// content_id values are pinned in AuditGateTests.
//
// Row IDs are deterministic: each capture mints the estate's high 64 bits
// followed by a per-substrate counter (Substrate.allocRowId), so two
// substrates on one estate that see the same verb sequence mint the same
// ids. The exact id sequence is pinned in VerbsParityVectorTests. Audit
// event IDs are content hashes too: appendAudit computes the SHA-256
// content ID via AuditGate.contentID, enabling G-Set deduplication and
// federation convergence.

import Foundation
import Testing
@testable import SubstrateLib
import SubstrateML
import SubstrateKernel
import SubstrateTypes

@Suite("Substrate verbs (cookbook §10)")
struct VerbsTests {

    private func freshSubstrate() -> Substrate {
        Substrate(estateUuid: UUID(uuidString: "12345678-9ABC-DEF0-0000-000000000000")!,
                  hlc: HLC(physicalTime: 0, logicalCount: 0, nodeID: 1))
    }

    private let dummyFP = Fingerprint256.zero

    private func anchor() -> LatticeAnchor {
        LatticeAnchor(udcCode: 0x0a0a_0000_0000_0000, qidPointer: 0x1234)
    }

    // MARK: - capture

    @Test func testCaptureCreatesActiveRow() {
        var s = freshSubstrate()
        guard case .success(let id) = s.capture(
            nounType: .drawer, adjectiveBitmap: 0, operationalBitmap: 0,
            provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP,
            actor: "test") else { Issue.record("expected capture success"); return }
        #expect(s.rows[id]?.state == .active)
        #expect(s.rowCountActive == 1)
        #expect(s.auditEvents.count == 1)
        #expect(s.auditEvents[0].verb == "capture")
    }

    @Test func testCaptureProposalCreatesPending() {
        var s = freshSubstrate()
        guard case .success(let id) = s.propose(
            adjectiveBitmap: 1, operationalBitmap: 0, provenanceBitmap: 0,
            latticeAnchor: anchor(), fingerprint: dummyFP, actor: "agent")
        else { Issue.record("expected propose success"); return }
        #expect(s.rows[id]?.state == .pending)
    }

    @Test func testCaptureWithoutAnchorFails() {
        var s = freshSubstrate()
        let res = s.capture(
            nounType: .drawer, adjectiveBitmap: 0, operationalBitmap: 0,
            provenanceBitmap: 0, latticeAnchor: LatticeAnchor(udcCode: 0, qidPointer: 0),
            fingerprint: dummyFP, actor: "test")
        #expect(res == .failure(.missingLatticeAnchor))
    }

    // MARK: - mutate

    @Test func testMutateConfirmPendingToAccepted() {
        var s = freshSubstrate()
        // state=pending(1), trust=canonical(3) so accepted+trust is
        // legal under S-1 (accepted ⇒ trust canonical, derived or proposed).
        let adjPending: Int64 = 1 | (3 << 18)
        guard case .success(let id) = s.capture(
            nounType: .proposal, adjectiveBitmap: adjPending, operationalBitmap: 0,
            provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP,
            actor: "a") else { Issue.record("expected capture success"); return }
        // state=accepted(3), trust=canonical(3)
        let adjAccepted: Int64 = 3 | (3 << 18)
        guard case .success = s.mutate(
            rowId: id, mutationKind: .confirm, newAdjectiveBitmap: adjAccepted,
            actor: "user") else { Issue.record("expected mutate success"); return }
        #expect(s.rows[id]?.state == .accepted)
        #expect(s.auditEvents.count == 2)
        #expect(s.auditEvents[1].verb.contains("confirm"))
    }

    @Test func testMutateRejectsInvalidTransition() {
        var s = freshSubstrate()
        guard case .success(let id) = s.capture(
            nounType: .drawer, adjectiveBitmap: 0, operationalBitmap: 0,
            provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP,
            actor: "a") else { Issue.record("expected capture success"); return }
        // Active → pending is not a legal transition.
        let adjPending: Int64 = 1
        let res = s.mutate(rowId: id, mutationKind: .confirm,
                           newAdjectiveBitmap: adjPending, actor: "user")
        guard case .failure(.invalidStateTransition) = res else {
            Issue.record("expected invalidStateTransition"); return
        }
    }

    // MARK: - forbidden-combination gate inside capture

    @Test func testForbiddenSecretPublicComboRejected() {
        var s = freshSubstrate()
        // sensitivity=48 (bits 6-11) AND exportability=32 (bits 12-17).
        let adj: Int64 = (48 << 6) | (32 << 12)
        let res = s.capture(
            nounType: .drawer, adjectiveBitmap: adj, operationalBitmap: 0,
            provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP,
            actor: "test")
        guard case .failure(.forbiddenStateCombination) = res else {
            Issue.record("expected forbiddenStateCombination"); return
        }
    }

    // MARK: - forbidden-combination gate inside mutate (canonical
    // rule set: the oracle delegates to ForbiddenCombinations.check,
    // so accepted rows are held to S-1 and S-4 (SPEC § 5.2; cookbook § 9.5,
    // § 2.3) exactly as on the LocusKit mutation path)
    //
    // These mirror the Rust accepted_* vectors in
    // rust/tests/verbs_parity_vectors.rs at the same strictness: a
    // refusal must name the rule that fired (the message leads with
    // "S-1:" or "S-4:") and leave the row and the audit trail as they
    // were; an allowed confirm must land the row in accepted with the
    // requested bits and append exactly one audit event.

    /// Everything a refused `mutate` must leave untouched, compared as
    /// one value. Mirrors the Rust `RowSnapshot`.
    private struct RowSnapshot: Equatable {
        let state: RowState
        let adjectiveBitmap: Int64
        let operationalBitmap: Int64
        let provenanceBitmap: Int64
        let auditEventsCount: Int
        let rowCountActive: Int64
    }

    private func rowSnapshot(_ s: Substrate, _ id: UUID) -> RowSnapshot? {
        guard let row = s.rows[id] else { return nil }
        return RowSnapshot(
            state: row.state,
            adjectiveBitmap: row.adjectiveBitmap,
            operationalBitmap: row.operationalBitmap,
            provenanceBitmap: row.provenanceBitmap,
            auditEventsCount: s.auditEvents.count,
            rowCountActive: s.rowCountActive)
    }

    /// Capture a pending proposal carrying `upper` (sensitivity /
    /// exportability / trust bits), then confirm it to accepted with
    /// the same upper bits. Returns the substrate, the row id, a
    /// snapshot taken just before the mutate, and the mutate result.
    private func confirmToAccepted(upperBits upper: Int64)
            -> (Substrate, UUID, RowSnapshot, Result<(), SubstrateError>)? {
        var s = freshSubstrate()
        // Pending (state bits 1): S-1 and S-4 bind only while a row is
        // accepted, so this capture is legal for every `upper` used here.
        guard case .success(let id) = s.capture(
            nounType: .proposal, adjectiveBitmap: upper | 1, operationalBitmap: 0,
            provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP,
            actor: "a"), let before = rowSnapshot(s, id) else {
            Issue.record("expected pending capture success"); return nil
        }
        // Accepted (state bits 3).
        let result = s.mutate(rowId: id, mutationKind: .confirm,
                              newAdjectiveBitmap: upper | 3, actor: "user")
        return (s, id, before, result)
    }

    /// Assert the confirm to accepted is refused with a
    /// forbidden-combination error whose message leads with `rule`
    /// ("S-1:" or "S-4:"), and that the refusal left the row and the
    /// audit trail unchanged.
    private func assertAcceptRefused(upperBits upper: Int64, rule: String) {
        guard let (s, id, before, result) = confirmToAccepted(upperBits: upper) else { return }
        guard case .failure(.forbiddenStateCombination(let message)) = result else {
            Issue.record("upper=\(upper): expected forbiddenStateCombination(\"\(rule)...\"), got \(result)")
            return
        }
        #expect(message.hasPrefix(rule),
                "upper=\(upper): expected rule \(rule) to fire, got \(message)")
        #expect(rowSnapshot(s, id) == before,
                "upper=\(upper): a refused mutate must leave the row and the audit trail unchanged")
    }

    /// Assert the confirm to accepted succeeds, lands the row in
    /// accepted with the requested bits, and appends one audit event.
    private func assertAcceptAllowed(upperBits upper: Int64) {
        guard let (s, id, before, result) = confirmToAccepted(upperBits: upper) else { return }
        guard case .success = result else {
            Issue.record("upper=\(upper): expected mutate success, got \(result)"); return
        }
        #expect(s.rows[id]?.state == .accepted)
        #expect(s.rows[id]?.adjectiveBitmap == upper | 3)
        #expect(s.auditEvents.count == before.auditEventsCount + 1,
                "a successful mutate appends exactly one audit event")
    }

    @Test func testAcceptedVerbatimTrustRejected() {
        // S-1: accepted + trust=verbatim(0) → illegal.
        assertAcceptRefused(upperBits: 0 << 18, rule: "S-1:")
    }

    @Test func testAcceptedObservedTrustRejected() {
        // S-1: accepted + trust=observed(1) → illegal.
        assertAcceptRefused(upperBits: 1 << 18, rule: "S-1:")
    }

    @Test func testAcceptedImportedTrustRejected() {
        // S-1: accepted + trust=imported(2) → illegal.
        assertAcceptRefused(upperBits: 2 << 18, rule: "S-1:")
    }

    @Test func testAcceptedUndeclaredTrustRejected() {
        // S-1: accepted + trust raw 7 is not a declared trust (declared raws
        // are 0-6), so it is refused. It is not admitted just because 7 is
        // numerically above canonical(3).
        assertAcceptRefused(upperBits: 7 << 18, rule: "S-1:")
    }

    @Test func testAcceptedAmbientTrustRejected() {
        // S-1: accepted + trust=ambient(6) → illegal. Ambient is a declared
        // trust, but S-1 admits only canonical(3), derived(4) and proposed(5)
        // (SPEC § 5.2 S-1).
        assertAcceptRefused(upperBits: 6 << 18, rule: "S-1:")
    }

    @Test func testAcceptedCanonicalTrustAllowed() {
        // S-1 boundary, inclusive: accepted + trust=canonical(3) → legal.
        assertAcceptAllowed(upperBits: 3 << 18)
    }

    @Test func testAcceptedRestrictedSensitivityRejected() {
        // S-4: accepted + sensitivity=restricted(32) → illegal even
        // with canonical trust, so the rejection is S-4 and not S-1.
        assertAcceptRefused(upperBits: (32 << 6) | (3 << 18), rule: "S-4:")
    }

    /// S-4 vector through the verb path: accepted + sensitivity=restricted(32)
    /// with canonical trust. Pins the whole refusal text, byte for byte, as
    /// the Rust port emits it (SPEC § 5.2 S-4).
    @Test func testAcceptedRestrictedSensitivityRefusalText() {
        guard let (_, _, _, result) = confirmToAccepted(upperBits: (32 << 6) | (3 << 18)) else { return }
        guard case .failure(.forbiddenStateCombination(let message)) = result else {
            Issue.record("expected forbiddenStateCombination, got \(result)")
            return
        }
        #expect(message == "S-4: accepted row must have sensitivity <= elevated")
    }

    @Test func testAcceptedElevatedSensitivityAllowed() {
        // S-4 boundary, inclusive: accepted + sensitivity=elevated(16) → legal.
        assertAcceptAllowed(upperBits: (16 << 6) | (3 << 18))
    }

    // MARK: - parity: the Verbs oracle agrees with
    // ForbiddenCombinations.check (the authority; the enumerated
    // cases above are the human-readable cross-check)

    /// True iff `ForbiddenCombinations.check` throws for the tuple.
    private func canonicalRejects(state: RowState, adjective: Int64) -> Bool {
        let fields = BitmapFields(
            adjective: UInt64(bitPattern: adjective),
            operational: 0, provenance: 0)
        do {
            try ForbiddenCombinations.check(state: state, fields: fields)
            return false
        } catch { return true }
    }

    @Test func testOracleParityWithCanonicalCheck() {
        // Representative grid over the adjective fields .check reads:
        // trust (bits 18-23) spans the S-1 boundary, sensitivity
        // (bits 6-11) spans the S-4 boundary and secret(48),
        // exportability (bits 12-17) spans public(32) for I-22.
        // The oracle is private, so parity is driven through its two
        // callers — capture (state .active / .pending) and mutate
        // (state .accepted) — proving the public verb surface is
        // faithful to the canonical rule set.
        let trusts: [Int64] = [0, 1, 2, 3, 4]
        let sensitivities: [Int64] = [0, 16, 32, 48]
        let exportabilities: [Int64] = [0, 32]

        for trust in trusts {
            for sens in sensitivities {
                for exp in exportabilities {
                    let upper = (sens << 6) | (exp << 12) | (trust << 18)

                    // Leg 1 — capture path, state .active (state bits 0).
                    var s1 = freshSubstrate()
                    let captured = s1.capture(
                        nounType: .drawer, adjectiveBitmap: upper,
                        operationalBitmap: 0, provenanceBitmap: 0,
                        latticeAnchor: anchor(), fingerprint: dummyFP,
                        actor: "parity")
                    let captureLegal: Bool
                    switch captured {
                    case .success: captureLegal = true
                    case .failure(.forbiddenStateCombination): captureLegal = false
                    case .failure(let other):
                        Issue.record("unexpected capture failure \(other) for adjective \(upper)")
                        continue
                    }
                    #expect(captureLegal == !canonicalRejects(state: .active, adjective: upper),
                            "capture/.check parity broken for adjective \(upper)")

                    // Leg 2 — mutate path, pending → accepted.
                    var s2 = freshSubstrate()
                    switch s2.capture(
                        nounType: .proposal, adjectiveBitmap: upper | 1,
                        operationalBitmap: 0, provenanceBitmap: 0,
                        latticeAnchor: anchor(), fingerprint: dummyFP,
                        actor: "parity") {
                    case .success(let id):
                        let mutated = s2.mutate(
                            rowId: id, mutationKind: .confirm,
                            newAdjectiveBitmap: upper | 3, actor: "parity")
                        let mutateLegal: Bool
                        switch mutated {
                        case .success: mutateLegal = true
                        case .failure(.forbiddenStateCombination): mutateLegal = false
                        case .failure(let other):
                            Issue.record("unexpected mutate failure \(other) for adjective \(upper | 3)")
                            continue
                        }
                        #expect(mutateLegal == !canonicalRejects(state: .accepted, adjective: upper | 3),
                                "mutate/.check parity broken for adjective \(upper | 3)")
                    case .failure(.forbiddenStateCombination):
                        // Pending capture itself blocked (I-22 tuples):
                        // must agree with .check at .pending.
                        #expect(canonicalRejects(state: .pending, adjective: upper | 1),
                                "pending capture rejected a tuple .check permits: \(upper | 1)")
                    case .failure(let other):
                        Issue.record("unexpected pending capture failure \(other) for adjective \(upper | 1)")
                    }
                }
            }
        }
    }

    @Test func testReanchorMovesAnchorAndRecordsEvent() throws {
        var s = freshSubstrate()
        let id = try s.capture(nounType: .drawer, adjectiveBitmap: 3 << 18,
            operationalBitmap: 7, provenanceBitmap: 9, latticeAnchor: anchor(),
            fingerprint: dummyFP).get()
        let before = try #require(s.rows[id])
        let count = s.auditEvents.count
        let next = LatticeAnchor(udcCode: 42, qidPointer: 7)
        try s.reanchor(rowId: id, newLatticeAnchor: next).get()
        let after = try #require(s.rows[id])
        #expect(after.latticeAnchor == next)
        #expect(after.adjectiveBitmap == before.adjectiveBitmap)
        #expect(after.operationalBitmap == before.operationalBitmap)
        #expect(after.provenanceBitmap == before.provenanceBitmap)
        #expect(s.auditEvents.count == count + 1)
        let event = try #require(s.auditEvents.last)
        #expect(event.verb == "reanchor")
        #expect(event.beforeLatticeAnchor == before.latticeAnchor)
        #expect(event.afterLatticeAnchor == next)
    }

    @Test func testReanchorUnknownRowFails() {
        var s = freshSubstrate()
        let id = UUID(uuidString: "00000000-0000-0000-0000-000000000099")!
        let count = s.auditEvents.count
        guard case .failure(let error) = s.reanchor(rowId: id, newLatticeAnchor: anchor()) else {
            Issue.record("expected rowNotFound"); return
        }
        #expect(error == .rowNotFound(id))
        #expect(s.auditEvents.count == count)
    }

    @Test func testMutateUnknownRowFails() {
        var s = freshSubstrate()
        let id = UUID(uuidString: "00000000-0000-0000-0000-000000000099")!
        let count = s.auditEvents.count
        guard case .failure(let error) = s.mutate(rowId: id, mutationKind: .confirm,
                                                  newAdjectiveBitmap: 0) else {
            Issue.record("expected rowNotFound"); return
        }
        #expect(error == .rowNotFound(id))
        #expect(s.auditEvents.count == count)
    }

    @Test func testWithdrawUnknownRowFails() {
        var s = freshSubstrate()
        let id = UUID(uuidString: "00000000-0000-0000-0000-000000000099")!
        let count = s.auditEvents.count
        guard case .failure(let error) = s.withdraw(rowId: id) else {
            Issue.record("expected rowNotFound"); return
        }
        #expect(error == .rowNotFound(id))
        #expect(s.auditEvents.count == count)
    }

    @Test func testExpungeUnknownRowFails() {
        var s = freshSubstrate()
        let id = UUID(uuidString: "00000000-0000-0000-0000-000000000099")!
        let count = s.auditEvents.count
        guard case .failure(let error) = s.expunge(rowId: id, reason: "test") else {
            Issue.record("expected rowNotFound"); return
        }
        #expect(error == .rowNotFound(id))
        #expect(s.auditEvents.count == count)
    }

    @Test func testReanchorTombstonedRowFails() throws {
        var s = freshSubstrate()
        let id = try s.capture(nounType: .drawer, adjectiveBitmap: 0, operationalBitmap: 0,
            provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP).get()
        try s.expunge(rowId: id, reason: "test").get()
        guard case .failure(let error) = s.reanchor(rowId: id, newLatticeAnchor: anchor()) else {
            Issue.record("expected alreadyTombstoned"); return
        }
        #expect(error == .alreadyTombstoned(id))
    }

    @Test func testReanchorWithoutAnchorFails() throws {
        var s = freshSubstrate()
        let id = try s.capture(nounType: .drawer, adjectiveBitmap: 0, operationalBitmap: 0,
            provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP).get()
        guard case .failure(let error) = s.reanchor(rowId: id, newLatticeAnchor: LatticeAnchor(udcCode: 0)) else {
            Issue.record("expected missingLatticeAnchor"); return
        }
        #expect(error == .missingLatticeAnchor)
        #expect(s.rows[id]?.latticeAnchor == anchor())
    }

    @Test func testExpungeAcceptedRowIsRefused() throws {
        var s = freshSubstrate()
        let content = Data("preserve me".utf8)
        let id = try s.capture(nounType: .proposal, adjectiveBitmap: 1 | (3 << 18),
            operationalBitmap: 0, provenanceBitmap: 0, latticeAnchor: anchor(),
            fingerprint: dummyFP, content: content).get()
        try s.mutate(rowId: id, mutationKind: .confirm, newAdjectiveBitmap: 3 | (3 << 18)).get()
        let count = s.auditEvents.count
        guard case .failure(let error) = s.expunge(rowId: id, reason: "test") else {
            Issue.record("expected invalidStateTransition"); return
        }
        #expect(error == .invalidStateTransition(from: .accepted, to: .tombstoned, verb: "expunge"))
        #expect(s.rows[id]?.state == .accepted)
        #expect(s.rows[id]?.content == content)
        #expect(s.auditEvents.count == count)
    }

    @Test func testExpungeEventRecordsTombstonedState() throws {
        var s = freshSubstrate()
        let id = try s.capture(nounType: .drawer, adjectiveBitmap: 0, operationalBitmap: 0,
            provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP).get()
        try s.expunge(rowId: id, reason: "test").get()
        let event = try #require(s.auditEvents.last)
        #expect(event.verb == "expunge")
        #expect(event.afterBitmaps.adjective & 0x3F == Int64(RowState.tombstoned.rawValue))
        #expect(RowState.tombstoned.rawValue == 33)
    }

    // MARK: - expunge

    @Test func testExpungeTombstonesAndClearsContent() {
        var s = freshSubstrate()
        guard case .success(let id) = s.capture(
            nounType: .drawer, adjectiveBitmap: 0, operationalBitmap: 0,
            provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP,
            content: Data("hello".utf8), actor: "test")
        else { Issue.record("expected capture success"); return }
        guard case .success = s.expunge(rowId: id, reason: "GDPR-request", actor: "user")
        else { Issue.record("expected expunge success"); return }
        #expect(s.rows[id]?.state == .tombstoned)
        #expect(s.rows[id]?.content == nil)
        #expect(s.rowCountActive == 0)
    }

    @Test func testExpungeTombstonedRowFails() {
        var s = freshSubstrate()
        guard case .success(let id) = s.capture(
            nounType: .drawer, adjectiveBitmap: 0, operationalBitmap: 0,
            provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP,
            actor: "test") else { Issue.record("expected capture success"); return }
        guard case .success = s.expunge(rowId: id, reason: "first", actor: "user")
        else { Issue.record("expected first expunge success"); return }
        let res = s.expunge(rowId: id, reason: "second", actor: "user")
        guard case .failure(.alreadyTombstoned) = res else {
            Issue.record("expected alreadyTombstoned"); return
        }
    }

    // MARK: - withdraw

    // Withdraw must update matrixF and matrixO so the state-field bucket
    // counts stay current.
    @Test func testWithdrawUpdatesMatrix() {
        var s = freshSubstrate()
        guard case .success(let id) = s.capture(
            nounType: .drawer, adjectiveBitmap: 0, operationalBitmap: 0,
            provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP,
            actor: "test") else { Issue.record("expected capture success"); return }

        // Record matrix state after capture.
        let matrixFBefore = s.matrixF
        let matrixOBefore = s.matrixO

        // Withdraw the row.
        guard case .success = s.withdraw(rowId: id, actor: "user")
        else { Issue.record("expected withdraw success"); return }

        // The matrix must have changed: withdraw moves the state field from
        // active to withdrawn, which changes the bit-slice bucket counts.
        // A no-op matrix update would leave them identical.
        #expect(s.matrixF != matrixFBefore,
                "matrixF must be updated by withdraw")
        #expect(s.matrixO != matrixOBefore,
                "matrixO must be updated by withdraw")
    }

    @Test func testWithdrawActiveToWithdrawn() {
        var s = freshSubstrate()
        guard case .success(let id) = s.capture(
            nounType: .drawer, adjectiveBitmap: 0, operationalBitmap: 0,
            provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP,
            actor: "test") else { Issue.record("expected capture success"); return }
        guard case .success = s.withdraw(rowId: id, actor: "user")
        else { Issue.record("expected withdraw success"); return }
        #expect(s.rows[id]?.state == .withdrawn)
        // Re-confirm to active per cookbook (withdrawn, confirm → active).
        let adjActive: Int64 = 0
        guard case .success = s.mutate(
            rowId: id, mutationKind: .confirm, newAdjectiveBitmap: adjActive,
            actor: "user") else { Issue.record("expected re-confirm success"); return }
        #expect(s.rows[id]?.state == .active)
    }

    // MARK: - recall

    @Test func testRecallFiltersByPredicate() {
        var s = freshSubstrate()
        _ = s.capture(nounType: .drawer, adjectiveBitmap: 0, operationalBitmap: 0,
                      provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP, actor: "a")
        _ = s.capture(nounType: .ambientSample, adjectiveBitmap: 0, operationalBitmap: 0,
                      provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP, actor: "a")
        let drawers = s.recall(matching: { $0.nounType == .drawer })
        #expect(drawers.count == 1)
    }

    // MARK: - HLC advancement on audit emission

    @Test func testAuditEventsAdvanceHLC() {
        var s = freshSubstrate()
        let h0 = s.hlc
        _ = s.capture(nounType: .drawer, adjectiveBitmap: 0, operationalBitmap: 0,
                      provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP, actor: "a")
        let h1 = s.hlc
        _ = s.capture(nounType: .drawer, adjectiveBitmap: 0, operationalBitmap: 0,
                      provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP, actor: "a")
        let h2 = s.hlc
        #expect(h0 < h1)
        #expect(h1 < h2)
    }

    // MARK: - row identity (deterministic counter per capture)

    @Test func testCaptureRowIdsAreUnique() {
        var s = freshSubstrate()
        guard case .success(let id1) = s.capture(
            nounType: .drawer, adjectiveBitmap: 0, operationalBitmap: 0,
            provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP, actor: "a"),
              case .success(let id2) = s.capture(
            nounType: .drawer, adjectiveBitmap: 0, operationalBitmap: 0,
            provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP, actor: "a")
        else { Issue.record("expected two capture successes"); return }
        // Each capture mints the next counter value, so two captures on one
        // substrate never collide.
        #expect(id1 != id2)
        #expect(s.rows.count == 2)
    }

    // MARK: - deterministic event IDs

    @Test func testVerbAuditEventIdIsDeterministicNotRandom() {
        // appendAudit computes a deterministic content ID via
        // AuditGate.contentID. Verify by capturing in one fresh substrate,
        // then recomputing the expected contentID from the same
        // estate/row/HLC fields and checking that the emitted event ID
        // matches.
        var s = freshSubstrate()
        guard case .success = s.capture(
            nounType: .drawer, adjectiveBitmap: 0, operationalBitmap: 0,
            provenanceBitmap: 0, latticeAnchor: anchor(), fingerprint: dummyFP,
            actor: "test") else { Issue.record("expected capture"); return }
        let eid = s.auditEvents[0].eventID
        // A random UUID would never equal a content-hash; verify the
        // event ID matches AuditGate.contentID for the same wire fields.
        let expected = AuditGate.contentID(
            estateUuid: s.estateUuid, rowId: s.auditEvents[0].rowId,
            hlc: s.auditEvents[0].hlc, verb: "capture",
            after: (0, 0, 0), afterAnchor: anchor())
        #expect(eid == expected,
                "verb appendAudit must compute deterministic contentID")
    }

}
