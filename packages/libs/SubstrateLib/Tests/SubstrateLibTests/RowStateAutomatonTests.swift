// RowStateAutomatonTests.swift
//
// Per-type coverage for the row-state finite-state automaton
// (cookbook § 9, § 10) in RowStateAutomaton.swift and its extensions: the § 9 edges,
// `validate`, and the I-22 / S-1 forbidden-combination checks.
// Tombstone coverage: ForbiddenCombinations.check does not throw for a tombstoned
// row with non-zero bitmaps (not persistence). Cookbook § 9.5 sets no invariant on
// a tombstoned row's flag bits; the tombstone gate is a table edge (SPEC § 5.2, S-3).

import Testing
@testable import SubstrateLib
import SubstrateML
import SubstrateKernel
import SubstrateTypes

@Suite("RowStateAutomaton transitions + forbidden combinations (cookbook §9)")
struct RowStateAutomatonTests {

    /// Cookbook §2.3 packing: state bits 0-5, sensitivity bits
    /// 6-11, exportability bits 12-17, trust bits 18-23.
    private func fields(stateRaw: UInt64 = 0, trustRaw: UInt64 = 0,
                        sensRaw: UInt64 = 0) -> BitmapFields {
        let adj = stateRaw | (sensRaw << 6) | (trustRaw << 18)
        return BitmapFields(adjective: adj, operational: 0, provenance: 0)
    }

    @Test func testValidateRejectsIllegalTransitions() {
        // Pending --promote--> is illegal (must observe first).
        do {
            _ = try RowStateAutomaton.validate(from: .pending, on: .promote,
                                               targetingFields: fields())
            Issue.record("expected illegalTransition")
        } catch RowStateError.illegalTransition {
            // expected
        } catch {
            Issue.record("expected illegalTransition, got \(error)")
        }
    }

    // MARK: - Edges out of contested and pending

    @Test("a contested row can be superseded: the lifecycle table admits contested → superseded, and validate passes it on zero fields")
    func contestedCanBeSuperseded() throws {
        // The verb table admits contested --supersede--> superseded;
        // the lifecycle table and the validate gate must admit it too.
        #expect(RowStateAutomaton.transition(from: .contested, on: .supersede) == .superseded)
        let next = try RowStateAutomaton.validate(
            from: .contested, on: .supersede,
            targetingFields: BitmapFields(adjective: 0, operational: 0, provenance: 0))
        #expect(next == .superseded)
    }

    @Test("a pending row cannot be superseded: the lifecycle table has no pending → superseded edge, and validate refuses the move")
    func pendingCannotBeSuperseded() {
        // Supersede is admitted only from active, accepted and contested. Pending
        // has no supersede edge; this test guards against one being added.
        #expect(RowStateAutomaton.transition(from: .pending, on: .supersede) == nil)
        do {
            _ = try RowStateAutomaton.validate(
                from: .pending, on: .supersede,
                targetingFields: BitmapFields(adjective: 0, operational: 0, provenance: 0))
            Issue.record("expected illegalTransition")
        } catch RowStateError.illegalTransition(let from, let verb) {
            #expect(from == .pending)
            #expect(verb == .supersede)
        } catch {
            Issue.record("expected illegalTransition, got \(error)")
        }
    }

    // MARK: - Mutate self-loops across the active cluster
    //
    // LOCUSKIT_SPEC refresh updates an active-cluster row (raws 0-3) in place
    // with one mutate audit event, so mutate leaves pending, contested and
    // accepted where they are, as it leaves active.

    @Test("a pending row mutates in place: the lifecycle table admits pending → pending on mutate, and validate passes it")
    func pendingMutateStaysPending() throws {
        #expect(RowStateAutomaton.transition(from: .pending, on: .mutate) == .pending)
        let next = try RowStateAutomaton.validate(
            from: .pending, on: .mutate,
            targetingFields: fields(stateRaw: UInt64(RowState.pending.rawValue)))
        #expect(next == .pending)
    }

    @Test("a contested row mutates in place: the lifecycle table admits contested → contested on mutate, and validate passes it")
    func contestedMutateStaysContested() throws {
        #expect(RowStateAutomaton.transition(from: .contested, on: .mutate) == .contested)
        let next = try RowStateAutomaton.validate(
            from: .contested, on: .mutate,
            targetingFields: fields(stateRaw: UInt64(RowState.contested.rawValue)))
        #expect(next == .contested)
    }

    @Test("an accepted row mutates in place: the lifecycle table admits accepted → accepted on mutate, validate passes it at canonical trust and refuses it below (S-1)")
    func acceptedMutateStaysAccepted() throws {
        #expect(RowStateAutomaton.transition(from: .accepted, on: .mutate) == .accepted)
        let next = try RowStateAutomaton.validate(
            from: .accepted, on: .mutate,
            targetingFields: fields(stateRaw: UInt64(RowState.accepted.rawValue), trustRaw: 3))
        #expect(next == .accepted)
        // The self-loop still runs the forbidden-combination check: a mutate
        // that drops an accepted row below canonical trust is refused.
        #expect(throws: RowStateError.violatesInvariant("S-1: accepted row must have trust canonical, derived or proposed")) {
            try RowStateAutomaton.validate(
                from: .accepted, on: .mutate,
                targetingFields: fields(stateRaw: UInt64(RowState.accepted.rawValue), trustRaw: 0))
        }
    }

    // MARK: - Edges out of accepted

    /// The four cookbook §9.3 edges out of accepted, in the §9 lifecycle
    /// vocabulary, each with the §10 verb-table string that carries it.
    /// `withdraw` is the §10 name of the lifecycle verb `retract`.
    private static let acceptedEdges: [(verb: RowVerb, next: RowState, verbTableVerb: String)] = [
        (.contest, .contested, "contest"),
        (.supersede, .superseded, "supersede"),
        (.retract, .withdrawn, "withdraw"),
        (.decay, .decayed, "decay"),
    ]

    @Test("the lifecycle table admits accepted → contested, superseded, withdrawn and decayed, the edges the verb table carries")
    func acceptedEdgesMatchTheVerbTable() throws {
        for edge in Self.acceptedEdges {
            #expect(RowStateAutomaton.transition(from: .accepted, on: edge.verb) == edge.next, "\(edge.verb)")
            #expect(RowStateAutomaton.canTransition(from: .accepted, to: edge.next, viaVerb: edge.verbTableVerb),
                    "the verb table carries accepted --\(edge.verbTableVerb)--> \(edge.next)")
            // The gate's check: an accepted row at canonical trust moves along the edge.
            let next = try RowStateAutomaton.validate(from: .accepted, on: edge.verb,
                targetingFields: fields(stateRaw: UInt64(edge.next.rawValue), trustRaw: 3))
            #expect(next == edge.next)
        }
    }

    @Test("the lifecycle table refuses every other verb from accepted, as the verb table refuses them: tombstone (S-3), observe, reject, promote, expire")
    func acceptedRefusesWhatTheVerbTableRefuses() {
        // mutate is the accepted self-loop (acceptedMutateStaysAccepted), not a
        // state move, so the § 10 verb table has nothing to refuse for it.
        let admitted = Set(Self.acceptedEdges.map(\.verb) + [.mutate])
        for verb in RowVerb.allCases where !admitted.contains(verb) {
            #expect(RowStateAutomaton.transition(from: .accepted, on: verb) == nil, "accepted --\(verb)--> is illegal")
        }
        // The verb table refuses the same moves under its own names.
        #expect(!RowStateAutomaton.canTransition(from: .accepted, to: .tombstoned, viaVerb: "expunge"), "S-3")
        #expect(!RowStateAutomaton.canTransition(from: .accepted, to: .active, viaVerb: "confirm"))
        #expect(!RowStateAutomaton.canTransition(from: .accepted, to: .rejected, viaVerb: "reject"))
        #expect(!RowStateAutomaton.canTransition(from: .accepted, to: .expired, viaVerb: "expire"))
    }

    /// A rejected row reaches only tombstoned: confirm is refused, expunge admitted.
    /// S-16; SUBSTRATELIB_SPEC § 5.2 (the § 10 verb table).
    @Test func rejectedAdmitsOnlyExpungeInTheVerbTable() {
        #expect(!RowStateAutomaton.canTransition(from: .rejected, to: .accepted, viaVerb: "confirm"))
        #expect(RowStateAutomaton.canTransition(from: .rejected, to: .tombstoned, viaVerb: "expunge"))
    }

    /// The verb-table route out of accepted to tombstoned: a row that left
    /// accepted by contest is expunged from contested (cookbook § 9.3,
    /// δ(contested, expunge) = tombstoned). S-3 bars only the direct
    /// accepted → tombstoned edge, so that edge stays refused in the same test.
    @Test("the verb table admits contested --expunge--> tombstoned (cookbook § 9.3) and refuses accepted --expunge--> tombstoned (S-3)")
    func contestedExpungeReachesTombstoned() {
        #expect(RowStateAutomaton.canTransition(from: .contested, to: .tombstoned, viaVerb: "expunge"),
                "cookbook § 9.3: δ(contested, expunge) = tombstoned")
        #expect(!RowStateAutomaton.canTransition(from: .accepted, to: .tombstoned, viaVerb: "expunge"),
                "S-3: an accepted row is never expunged directly")
    }

    @Test func s2WithdrawnMustEncodeItsState() {
        #expect(throws: RowStateError.violatesInvariant("S-2: withdrawn state must encode state=18")) {
            try ForbiddenCombinations.check(state: .withdrawn, fields: fields(stateRaw: 0))
        }
        #expect(throws: Never.self) {
            try ForbiddenCombinations.check(state: .withdrawn, fields: fields(stateRaw: 18))
        }
    }

    @Test func s2RejectedMustEncodeItsState() {
        #expect(throws: RowStateError.violatesInvariant("S-2: rejected state must encode state=32")) {
            try ForbiddenCombinations.check(state: .rejected, fields: fields(stateRaw: 0))
        }
        #expect(throws: Never.self) {
            try ForbiddenCombinations.check(state: .rejected, fields: fields(stateRaw: 32))
        }
    }

    @Test func verbTableOnlyEdgesAreAdmitted() {
        let edges: [(RowState, RowState, String)] = [
            (.pending, .accepted, "confirm"),
            (.pending, .accepted, "automated_confirm"),
            (.pending, .accepted, "actuator_confirm"),
            (.contested, .accepted, "confirm"),
            (.superseded, .withdrawn, "withdraw"),
            (.decayed, .withdrawn, "withdraw"),
            (.expired, .withdrawn, "withdraw"),
            (.superseded, .decayed, "lineage_advance"),
        ]
        for (from, to, verb) in edges {
            #expect(RowStateAutomaton.canTransition(from: from, to: to, viaVerb: verb),
                    "\(from) --\(verb)--> \(to)")
        }
    }

    // MARK: - S-1: accepted requires canonical, derived or proposed trust

    @Test func testAcceptedRequiresCanonicalTrust() {
        // §2.3 raws: accepted=3, trust.verbatim=0, trust.canonical=3.
        // accepted with trust=verbatim(0) must fail.
        do {
            try ForbiddenCombinations.check(
                state: .accepted,
                fields: fields(stateRaw: UInt64(RowState.accepted.rawValue), trustRaw: 0, sensRaw: 0))
            Issue.record("expected S-1 violation for accepted + trust=verbatim")
        } catch RowStateError.violatesInvariant {
            // expected
        } catch {
            Issue.record("expected violatesInvariant, got \(error)")
        }
        // Same row with trust=canonical(3) must pass.
        #expect(throws: Never.self) {
            try ForbiddenCombinations.check(
                state: .accepted,
                fields: fields(stateRaw: UInt64(RowState.accepted.rawValue), trustRaw: 3, sensRaw: 0))
        }
    }

    @Test func testAcceptedRefusesTrustOutsideCanonicalToProposed() {
        // S-1 admits only canonical (3), derived (4) and proposed (5) on an
        // accepted row (SPEC § 5.2 S-1, cookbook § 2.3). Verbatim, observed and
        // imported (0-2) are below canonical; ambient (6) is declared but not
        // admitted; 7 and 63 are not declared trust raws (AuditTrust in
        // AuditGate.swift). The message leads with "S-1:".
        for trustRaw: UInt64 in [0, 1, 2, 6, 7, 63] {
            do {
                try ForbiddenCombinations.check(
                    state: .accepted,
                    fields: fields(stateRaw: UInt64(RowState.accepted.rawValue), trustRaw: trustRaw))
                Issue.record("expected S-1 violation for accepted + trust raw \(trustRaw)")
            } catch RowStateError.violatesInvariant(let message) {
                #expect(message.hasPrefix("S-1:"), "trust raw \(trustRaw): got \(message)")
            } catch {
                Issue.record("expected violatesInvariant, got \(error)")
            }
        }
    }

    @Test func testAcceptedAllowsCanonicalDerivedAndProposedTrust() {
        // Control: canonical=3, derived=4 and proposed=5 (AuditTrust) are the
        // trusts S-1 admits on an accepted row.
        for trustRaw: UInt64 in [3, 4, 5] {
            #expect(throws: Never.self) {
                try ForbiddenCombinations.check(
                    state: .accepted,
                    fields: fields(stateRaw: UInt64(RowState.accepted.rawValue), trustRaw: trustRaw))
            }
        }
    }

    // MARK: - tombstoned rows (no § 9.5 tombstoned invariant)

    @Test func testTombstonedPreservesBitmaps() {
        // Named for persistence, but the assertions check only that
        // ForbiddenCombinations.check does not throw for a tombstoned row with
        // non-zero bitmaps; persistence through tombstone is not asserted.
        // Cookbook § 9.5 sets no invariant on a tombstoned row's flag bits.
        #expect(throws: Never.self) {
            try ForbiddenCombinations.check(
                state: .tombstoned,
                fields: BitmapFields(adjective: 1, operational: 0, provenance: 0))
        }
        #expect(throws: Never.self) {
            try ForbiddenCombinations.check(
                state: .tombstoned,
                fields: BitmapFields(adjective: 0, operational: 0, provenance: 0xCAFE))
        }
    }

    // MARK: - I-22: secret cannot be exportable

    @Test func testI22SecretCannotBeExportable() {
        // sensitivity=secret(48) bits 6-11, exportability=public(32) bits 12-17.
        let adj: UInt64 = (48 << 6) | (32 << 12)
        do {
            try ForbiddenCombinations.check(
                state: .active,
                fields: BitmapFields(adjective: adj, operational: 0, provenance: 0))
            Issue.record("expected I-22 violation")
        } catch RowStateError.violatesInvariant {
            // expected
        } catch {
            Issue.record("expected violatesInvariant, got \(error)")
        }
    }

    @Test func testI22SecretNonPublicOk() {
        // secret(48), exportability=private(0) → legal.
        let adj: UInt64 = 48 << 6
        #expect(throws: Never.self) {
            try ForbiddenCombinations.check(
                state: .active,
                fields: BitmapFields(adjective: adj, operational: 0, provenance: 0))
        }
    }

    /// S-4 vector: accepted + sensitivity=restricted(32) with canonical trust,
    /// on the validate path. The whole refusal text is pinned, not a prefix:
    /// the Rust port emits the same string byte for byte (SPEC § 5.2 S-4).
    @Test func acceptedRestrictedSensitivityRefusalText() {
        #expect(throws: RowStateError.violatesInvariant("S-4: accepted row must have sensitivity <= elevated")) {
            try RowStateAutomaton.validate(
                from: .accepted, on: .mutate,
                targetingFields: fields(stateRaw: UInt64(RowState.accepted.rawValue), trustRaw: 3, sensRaw: 32))
        }
    }
}
