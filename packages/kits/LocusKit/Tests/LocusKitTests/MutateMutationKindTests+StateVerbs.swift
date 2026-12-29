// MutateMutationKindTests+StateVerbs.swift
// The contest, resolve, supersede, accept and reject tests of MutateMutationKindTests.

import Testing
import SubstrateTypes
import Foundation
import PersistenceKit
@testable import LocusKit

extension MutateMutationKindTests {

    // MARK: - §9.2 contest: active → contested

    @Test(".contest moves an active drawer to .contested")
    func contest_fromActive_becomesContested() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(in: estate)
        #expect(drawer.state == .active)

        try await estate.mutate(rowID: drawer.id, kind: .contest, now: TestInstant.now)

        let after = try await peek(estate, id: drawer.id)
        #expect(after.state == .contested, "state should be .contested after .contest")
    }

    // MARK: - §9.2 resolve: contested → active (guard: only from contested)

    @Test(".resolve on a contested drawer returns it to .active")
    func resolve_fromContested_becomesActive() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(in: estate)
        // Contest first so resolve has a valid source state.
        try await estate.mutate(rowID: drawer.id, kind: .contest, now: TestInstant.now)
        let contested = try await peek(estate, id: drawer.id)
        #expect(contested.state == .contested)

        try await estate.mutate(rowID: drawer.id, kind: .resolve, now: TestInstant.now)

        let after = try await peek(estate, id: drawer.id)
        #expect(after.state == .active, "resolve should return a contested row to .active")
    }

    @Test(".resolve on a non-contested drawer throws the guard error")
    func resolve_fromActive_throwsGuard() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(in: estate)
        // Row is active — resolve is not valid from active state.
        let thrown = await #expect(throws: LocusKitError.self) {
            try await estate.mutate(rowID: drawer.id, kind: .resolve, now: TestInstant.now)
        }
        if case .invalidContent(let msg)? = thrown {
            #expect(msg.contains("resolve"), "error should mention 'resolve'")
            #expect(msg.contains("contested"), "error should mention 'contested'")
        } else {
            Issue.record("expected LocusKitError.invalidContent, got \(String(describing: thrown))")
        }
    }

    // MARK: - §9.2 supersede: active → superseded

    @Test(".supersede moves an active drawer to .superseded")
    func supersede_fromActive_becomesSuperseded() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(in: estate)

        try await estate.mutate(rowID: drawer.id, kind: .supersede, now: TestInstant.now)

        let after = try await peek(estate, id: drawer.id)
        #expect(after.state == .superseded, "state should be .superseded after .supersede")
    }

    @Test("mutate_supersede_from_contested_becomes_superseded_with_one_audit_row")
    func mutate_supersede_from_contested_becomes_superseded_with_one_audit_row() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(in: estate)
        try await estate.mutate(rowID: drawer.id, kind: .contest, now: TestInstant.now)
        let contested = try await peek(estate, id: drawer.id)
        #expect(contested.state == .contested)
        let before = try await estate._auditEventCount(rowID: drawer.id)

        try await estate.mutate(rowID: drawer.id, kind: .supersede, now: TestInstant.now)

        let after = try await peek(estate, id: drawer.id)
        #expect(after.state == .superseded, "state should be .superseded after .supersede from .contested")
        #expect(after.adjectiveBitmap & ~63 == contested.adjectiveBitmap & ~63, "only the state moves")
        #expect(try await estate._auditEventCount(rowID: drawer.id) == before + 1, "one audit row")
    }

    // MARK: - §9.2 accept: active → accepted (requires trust canonical, derived or proposed, S-1)

    @Test(".accept on an active drawer with trust canonical produces .accepted")
    func accept_withCanonicalTrust_becomesAccepted() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(in: estate)

        // Lift trust to .canonical so the S-1 guard and gate both pass.
        try await estate.mutate(rowID: drawer.id, kind: .correctTrust(.canonical), now: TestInstant.now)
        let withTrust = try await peek(estate, id: drawer.id)
        #expect(withTrust.trust == .canonical)

        try await estate.mutate(rowID: drawer.id, kind: .accept, now: TestInstant.now)

        let after = try await peek(estate, id: drawer.id)
        #expect(after.state == .accepted, "state should be .accepted after .accept with canonical trust")
    }

    @Test("an accepted drawer is contested, superseded or withdrawn through the estate verbs, one audit row each; the lifecycle table admits the cookbook §9.3 edges out of accepted",
          arguments: ["contest", "supersede", "withdraw"])
    func acceptedDrawer_leavesAcceptedAlongItsEdges(_ verb: String) async throws {
        let estate = try await makeEstate()
        let drawer = try await captureAccepted(in: estate)
        let accepted = try await peek(estate, id: drawer.id)
        let before = try await estate._auditEventCount(rowID: drawer.id)
        let expected: State
        switch verb {
        case "contest":
            try await estate.mutate(rowID: drawer.id, kind: .contest, now: TestInstant.now)
            expected = .contested
        case "supersede":
            try await estate.mutate(rowID: drawer.id, kind: .supersede, now: TestInstant.now)
            expected = .superseded
        default:
            try await estate.withdraw(rowID: drawer.id, reason: "test", now: TestInstant.now)
            expected = .withdrawn
        }
        let after = try await peek(estate, id: drawer.id)
        #expect(after.state == expected, "\(verb)")
        #expect(after.adjectiveBitmap & ~63 == accepted.adjectiveBitmap & ~63, "\(verb): only the state moves")
        #expect(try await estate._auditEventCount(rowID: drawer.id) == before + 1, "\(verb): one audit row")
    }

    @Test("an accepted drawer still refuses reject through the estate verbs")
    func acceptedDrawer_refusesReject() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureAccepted(in: estate)
        await #expect(throws: LocusKitError.self) {
            try await estate.mutate(rowID: drawer.id, kind: .reject, now: TestInstant.now)
        }
        #expect(try await peek(estate, id: drawer.id).state == .accepted)
    }

    @Test(".accept throws S-1 guard when trust is below canonical")
    func accept_withLowTrust_throwsS1Guard() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(in: estate)
        // trust defaults to .verbatim (raw 0) — below canonical (raw 3).
        #expect(drawer.trust == .verbatim)

        let thrown = await #expect(throws: LocusKitError.self) {
            try await estate.mutate(rowID: drawer.id, kind: .accept, now: TestInstant.now)
        }
        if case .invalidContent(let msg)? = thrown {
            #expect(msg.contains("S-1") || msg.contains("canonical"), "error should mention S-1 or canonical trust")
        } else {
            Issue.record("expected LocusKitError.invalidContent, got \(String(describing: thrown))")
        }
    }

    // MARK: - §9.2 reject: gate-enforced (only from pending; active throws)

    @Test(".reject from an active drawer throws — automaton gate enforces pending-only")
    func reject_fromActive_throwsGateViolation() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(in: estate)
        // reject is only legal from pending per cookbook §9.2.
        // An active row raises a gate discipline violation.
        await #expect(throws: LocusKitError.self) {
            try await estate.mutate(rowID: drawer.id, kind: .reject, now: TestInstant.now)
        }
    }
}
