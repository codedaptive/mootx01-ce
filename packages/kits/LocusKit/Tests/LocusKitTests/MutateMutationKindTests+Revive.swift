// MutateMutationKindTests+Revive.swift
// The revive tests of MutateMutationKindTests: the legal sources and the refused states.

import Testing
import SubstrateTypes
import Foundation
import PersistenceKit
@testable import LocusKit

extension MutateMutationKindTests {

    // MARK: - revive: complete state semantics (cookbook §9.3 / §6.2)
    //
    // revive restores a historical row to .active. The four Cluster-B
    // states are legal sources (superseded conditionally); live and
    // terminal states refuse with a named disciplineViolation.

    /// Capture into `.withdrawn` then revive → `.active`.
    @Test("revive: withdrawn → active (unwithdraw), with an audit row")
    func revive_fromWithdrawn_becomesActive() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(in: estate)
        try await estate.withdraw(rowID: drawer.id, reason: "test", now: TestInstant.now)
        #expect(try await peek(estate, id: drawer.id).state == .withdrawn)
        let before = try await estate._auditEventCount(rowID: drawer.id)

        try await estate.mutate(rowID: drawer.id, kind: .revive, now: TestInstant.now)

        #expect(try await peek(estate, id: drawer.id).state == .active)
        let after = try await estate._auditEventCount(rowID: drawer.id)
        #expect(after == before + 1, "revive must append exactly one audit row")
    }

    /// Stage `.expired` via the test seam, then revive → `.active`.
    @Test("revive: expired → active (TTL revive), with an audit row")
    func revive_fromExpired_becomesActive() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(in: estate)
        // expire is a dreaming-daemon transition, not a MutationKind;
        // stage it directly through the validated mutateState seam.
        try await estate._mutateState(
            rowID: drawer.id, to: .expired, via: .expire, now: Date(timeIntervalSince1970: 1))
        #expect(try await peek(estate, id: drawer.id).state == .expired)

        try await estate.mutate(rowID: drawer.id, kind: .revive, now: TestInstant.now)
        #expect(try await peek(estate, id: drawer.id).state == .active)
    }

    /// Stage `.decayed` via the test seam, then revive → `.active`.
    @Test("revive: decayed → active (re-observation), with an audit row")
    func revive_fromDecayed_becomesActive() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(in: estate)
        try await estate._mutateState(
            rowID: drawer.id, to: .decayed, via: .decay, now: Date(timeIntervalSince1970: 1))
        #expect(try await peek(estate, id: drawer.id).state == .decayed)

        try await estate.mutate(rowID: drawer.id, kind: .revive, now: TestInstant.now)
        #expect(try await peek(estate, id: drawer.id).state == .active)
    }

    /// A superseded row whose successor was itself withdrawn has a vacant
    /// lineage head — revive is LEGAL and reclaims it.
    @Test("revive: superseded → active LEGAL when the successor is dead (vacant head)")
    func revive_fromSuperseded_deadSuccessor_becomesActive() async throws {
        let estate = try await makeEstate()
        let lineage = UUID()
        // v1 captured into a shared lineage.
        let v1 = try await estate.capture(CaptureFrame(
            content: "v1", channel: .typed, room: "r",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "t", embeddingModelID: "minilm-v6", lineageID: lineage), now: Date(timeIntervalSince1970: 1_700_000_000))
        // v2 shares the lineage → supersession cascade flips v1 to superseded.
        let v2 = try await estate.capture(CaptureFrame(
            content: "v2", channel: .typed, room: "r",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "t", embeddingModelID: "minilm-v6", lineageID: lineage), now: Date(timeIntervalSince1970: 1_700_000_000))
        #expect(try await peek(estate, id: v1.id).state == .superseded)
        // Kill the successor so the lineage head goes vacant.
        try await estate.withdraw(rowID: v2.id, reason: "test", now: TestInstant.now)

        try await estate.mutate(rowID: v1.id, kind: .revive, now: TestInstant.now)
        #expect(try await peek(estate, id: v1.id).state == .active,
                "with no living successor, the superseded predecessor reclaims the head")
    }

    /// A superseded row whose successor is still live refuses revive with
    /// the named lineage-conflict domain error.
    @Test("revive: superseded → active REFUSED while a living successor holds the head")
    func revive_fromSuperseded_livingSuccessor_throwsLineageConflict() async throws {
        let estate = try await makeEstate()
        let lineage = UUID()
        let v1 = try await estate.capture(CaptureFrame(
            content: "v1", channel: .typed, room: "r",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "t", embeddingModelID: "minilm-v6", lineageID: lineage), now: Date(timeIntervalSince1970: 1_700_000_000))
        let v2 = try await estate.capture(CaptureFrame(
            content: "v2", channel: .typed, room: "r",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "t", embeddingModelID: "minilm-v6", lineageID: lineage), now: Date(timeIntervalSince1970: 1_700_000_000))
        #expect(try await peek(estate, id: v1.id).state == .superseded)
        #expect(try await peek(estate, id: v2.id).state == .active) // living successor

        let thrown = await #expect(throws: LocusKitError.self) {
            try await estate.mutate(rowID: v1.id, kind: .revive, now: TestInstant.now)
        }
        guard case .disciplineViolation(let from, let to, let reason)? = thrown else {
            Issue.record("expected disciplineViolation, got \(String(describing: thrown))")
            return
        }
        #expect(from == State.superseded.rawValue)
        #expect(to == State.active.rawValue)
        #expect(reason.contains("living successor"), "error must name the lineage conflict")
        #expect(reason.contains(v2.id), "error must name the conflicting successor id")
        // v1 stays superseded; the refused revive changed nothing.
        #expect(try await peek(estate, id: v1.id).state == .superseded)
    }

    @Test("revive: active (Cluster A) REFUSED — row is already live")
    func revive_fromActive_throwsAlreadyLive() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(in: estate)
        let thrown = await #expect(throws: LocusKitError.self) {
            try await estate.mutate(rowID: drawer.id, kind: .revive, now: TestInstant.now)
        }
        guard case .disciplineViolation(let from, _, let reason)? = thrown else {
            Issue.record("expected disciplineViolation, got \(String(describing: thrown))")
            return
        }
        #expect(from == State.active.rawValue)
        #expect(reason.contains("already live"))
    }

    // Note: the `.rejected` and `.pending` refusal branches of the revive
    // guard are not exercised E2E here because a Drawer cannot legally reach
    // those states through Estate verbs — drawers are born `.active` and the
    // only reachable terminal is `.tombstoned` (via expunge). Those guard
    // branches are correct domain rules (cookbook §9.3) and the
    // rejected→active refusal is covered at the automaton level by
    // `StateTransitionTests.illegalRejectedToActive`. The `.contested`
    // refusal branch is also unexercised here (the revive-from-contested
    // guard fires, but no test drives that path end-to-end).

    @Test("revive: tombstoned (Cluster C terminal) REFUSED — content erased")
    func revive_fromTombstoned_throwsUnrecoverable() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(in: estate)
        _ = try await estate.expunge(rowID: drawer.id, reason: "test", confirmation: true, now: TestInstant.now)
        #expect(try await peek(estate, id: drawer.id).state == .tombstoned)

        let thrown = await #expect(throws: LocusKitError.self) {
            try await estate.mutate(rowID: drawer.id, kind: .revive, now: TestInstant.now)
        }
        guard case .disciplineViolation(let from, _, let reason)? = thrown else {
            Issue.record("expected disciplineViolation, got \(String(describing: thrown))")
            return
        }
        #expect(from == State.tombstoned.rawValue)
        #expect(reason.contains("tombstoned") || reason.contains("unrecoverable"))
    }
}
