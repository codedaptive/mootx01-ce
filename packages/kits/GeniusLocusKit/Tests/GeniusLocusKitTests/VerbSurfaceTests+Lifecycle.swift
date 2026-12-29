// VerbSurfaceTests+Lifecycle.swift
// VerbSurfaceTests: mutate, withdraw, expunge and reanchor round-trips, and the caller's instant on the
// audit row mutate, withdraw and reanchor write (suite declared in VerbSurfaceTests.swift).

import Testing
import Foundation
import AriaLexiconLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension VerbSurfaceTests {
    // MARK: - mutate round-trip

    /// `capture` then `mutate(.confirm)`: the call reaches LocusKit's
    /// live mutate path through the GLK boundary and transitions the
    /// row's confirmation axis to `.userConfirmed`. Verified by recalling
    /// the row under a user-confirmed frame and reading its confirmation.
    @Test
    func mutateConfirmRoundTripTransitionsConfirmation() async throws {
        let (kit, handle) = try await openOneEstate()
        let stored = try await kit.capture(handle, captureFrame(content: "mutate target"), now: Self.writeInstant)
        try await kit.mutate(handle, MutateFrame(rowID: stored.id, kind: .confirm), now: Self.writeInstant)

        // The row now satisfies a user-confirmed recall frame.
        let confirmedFrame = RecallFrame(
            filterChain: [.userConfirmed],
            hydrationLevel: .structured,
            ordering: .byEventTimeDesc
        )
        let rows = try await kit.recall(handle, confirmedFrame, now: Self.writeInstant)
        let row = try #require(rows.first { $0.id == stored.id },
                               "confirmed row should appear in a user-confirmed recall")
        #expect(row.confirmation == .userConfirmed)
    }

    /// `.reject` on an active row: the verb dispatches to LocusKit. The automaton gate rejects active→rejected (only pending
    /// may reject per cookbook §9.2), so the GLK surface re-raises as
    /// `VerbError.underlyingEstateFailure`. This confirms the dispatch chain
    /// routes through the live LocusKit path, not a "not supported" stub.
    @Test
    func mutateRejectFromActive_raisesUnderlyingEstateFailure() async throws {
        let (kit, handle) = try await openOneEstate()
        let stored = try await kit.capture(handle, captureFrame(content: "reject target"), now: Self.writeInstant)
        let thrown = await #expect(throws: VerbError.self) {
            try await kit.mutate(handle, MutateFrame(rowID: stored.id, kind: .reject), now: Self.writeInstant)
        }
        // The gate throws LocusKitError.invalidContent (not the "not yet
        // implemented" sentinel), so GLK maps it to underlyingEstateFailure.
        if case .underlyingEstateFailure(let verb, _)? = thrown {
            #expect(verb == "mutate")
        } else {
            Issue.record("expected .underlyingEstateFailure(verb: \"mutate\", ...), got \(String(describing: thrown))")
        }
    }

    /// `.contest` on an active row succeeds: the row transitions to `.contested`
    /// and a subsequent `.resolve` returns it to `.active`. Verifies the
    /// state-axis round-trip through the GLK boundary.
    @Test
    func mutateContestThenResolve_roundTrip() async throws {
        let (kit, handle) = try await openOneEstate()
        let stored = try await kit.capture(handle, captureFrame(content: "contest-resolve target"), now: Self.writeInstant)

        // contest: active → contested
        try await kit.mutate(handle, MutateFrame(rowID: stored.id, kind: .contest), now: Self.writeInstant)

        // resolve: contested → active
        try await kit.mutate(handle, MutateFrame(rowID: stored.id, kind: .resolve), now: Self.writeInstant)
        // No throw == round-trip success; the test is structural (the GLK
        // boundary dispatched and LocusKit's automaton accepted both transitions).
    }

    // MARK: - withdraw round-trip

    /// `capture` then `withdraw`: the row's state flips to
    /// `.withdrawn`; a recall scoped to active rows no longer sees it.
    @Test
    func withdrawRoundTrip() async throws {
        let (kit, handle) = try await openOneEstate()
        let stored = try await kit.capture(handle, captureFrame(content: "withdraw target"), now: Self.writeInstant)
        try await kit.withdraw(handle, WithdrawFrame(rowID: stored.id, reason: "verb tests"), now: Self.writeInstant)
        let activeRows = try await kit.recall(handle, recallAllActive(), now: Self.writeInstant)
        #expect(!activeRows.contains { $0.id == stored.id },
                "withdrawn drawer should not appear in active-only recall")
    }

    /// `capture` → `withdraw` → `mutate(.revive)`: the revive verb reaches
    /// LocusKit through the GLK dispatch surface (the layer ARIA calls) and
    /// a withdrawn row returns to active-recall. Exercises a newly-legal
    /// revive transition end to end across the composition boundary.
    @Test
    func mutateReviveFromWithdrawn_roundTrip() async throws {
        let (kit, handle) = try await openOneEstate()
        let stored = try await kit.capture(handle, captureFrame(content: "revive target"), now: Self.writeInstant)
        try await kit.withdraw(handle, WithdrawFrame(rowID: stored.id, reason: "verb tests"), now: Self.writeInstant)
        #expect(!(try await kit.recall(handle, recallAllActive(), now: Self.writeInstant)).contains { $0.id == stored.id })

        // revive: withdrawn → active through the GLK verb surface.
        try await kit.mutate(handle, MutateFrame(rowID: stored.id, kind: .revive), now: Self.writeInstant)
        let activeRows = try await kit.recall(handle, recallAllActive(), now: Self.writeInstant)
        #expect(activeRows.contains { $0.id == stored.id },
                "revived drawer should reappear in active-only recall")
    }

    // MARK: - expunge round-trip

    /// Confirmation gate fires before dispatch — an expunge without
    /// `confirmation = true` raises `VerbError.expungeNotConfirmed` at
    /// the GLK boundary, the substrate is never reached.
    @Test
    func expungeWithoutConfirmationRaisesGuard() async throws {
        let (kit, handle) = try await openOneEstate()
        let thrown = await #expect(throws: VerbError.self) {
            _ = try await kit.expunge(handle, ExpungeFrame(rowID: "any", reason: "test", confirmation: false), now: Self.writeInstant)
        }
        if case .expungeNotConfirmed? = thrown {} else {
            Issue.record("expected .expungeNotConfirmed, got \(String(describing: thrown))")
        }
    }

    /// With confirmation, expunge runs LocusKit's live verb body: the
    /// row is tombstoned (content zeroed, `tombstonedAt` stamped), so a
    /// recall scoped to active rows no longer sees it. Mirrors the
    /// `withdraw` round-trip — expunge is the heavier sticky tombstone.
    @Test
    func expungeWithConfirmationTombstonesRow() async throws {
        let (kit, handle) = try await openOneEstate()
        let stored = try await kit.capture(handle, captureFrame(content: "expunge target"), now: Self.writeInstant)
        _ = try await kit.expunge(handle, ExpungeFrame(
            rowID: stored.id, reason: "verb tests", confirmation: true
        ), now: Self.writeInstant)
        let activeRows = try await kit.recall(handle, recallAllActive(), now: Self.writeInstant)
        #expect(!activeRows.contains { $0.id == stored.id },
                "expunged drawer should not appear in active-only recall")
    }

    /// LocusKit S-3 protects the row: the GLK expunge verb, which the
    /// ARIA erase, the community duplicate resolution and the consolidation
    /// defrag all call, refuses a drawer that was accepted and then contested,
    /// superseded or withdrawn. The refusal is the typed
    /// `VerbError.everAcceptedRefused` (the remap compares LocusKit's reason
    /// whole), and the drawer keeps its content. Rust twin:
    /// `glk_expunge_refuses_a_drawer_that_was_ever_accepted`.
    @Test
    func expungeRefusesADrawerThatWasEverAccepted() async throws {
        for exit in ["contest", "supersede", "withdraw"] {
            let (kit, handle) = try await openOneEstate()
            let stored = try await kit.capture(handle, captureFrame(content: "ever accepted \(exit)"), now: Self.writeInstant)
            let at = Self.writeInstant
            try await kit.mutate(handle, MutateFrame(rowID: stored.id, kind: .correctTrust(.canonical)), now: at)
            try await kit.mutate(handle, MutateFrame(rowID: stored.id, kind: .accept), now: at)
            switch exit {
            case "contest": try await kit.mutate(handle, MutateFrame(rowID: stored.id, kind: .contest), now: at)
            case "supersede": try await kit.mutate(handle, MutateFrame(rowID: stored.id, kind: .supersede), now: at)
            default: try await kit.withdraw(handle, WithdrawFrame(rowID: stored.id, reason: "test"), now: at)
            }
            let thrown = await #expect(throws: VerbError.self) {
                _ = try await kit.expunge(handle, ExpungeFrame(rowID: stored.id, reason: "agent", confirmation: true), now: at)
            }
            guard case .everAcceptedRefused(let verb)? = thrown else {
                Issue.record("\(exit): expected everAcceptedRefused, got \(String(describing: thrown))"); continue
            }
            #expect(verb == "expunge")
            let after = try #require(try await kit.drawerById(in: handle, rowID: stored.id))
            #expect(after.tombstonedAt == nil && after.content == "ever accepted \(exit)", "\(exit): the drawer survives")
        }
    }

    // MARK: - reanchor round-trip

    /// An empty reanchor (neither room nor lattice) raises
    /// `VerbError.emptyReanchor` at the GLK boundary; the substrate
    /// is never reached.
    @Test
    func reanchorEmptyRaisesGuard() async throws {
        let (kit, handle) = try await openOneEstate()
        let thrown = await #expect(throws: VerbError.self) {
            try await kit.reanchor(handle, ReanchorFrame(rowID: "any"), now: Self.writeInstant)
        }
        if case .emptyReanchor? = thrown {} else {
            Issue.record("expected .emptyReanchor, got \(String(describing: thrown))")
        }
    }

    /// `capture` then `reanchor`: the drawer's lattice anchor moves to
    /// the supplied target. Recall sees the updated anchor on the returned
    /// row. Mirrors `withdrawRoundTrip`.
    @Test
    func reanchorRoundTrip() async throws {
        let (kit, handle) = try await openOneEstate()
        let stored = try await kit.capture(handle, captureFrame(content: "reanchor target"), now: Self.writeInstant)
        // Reanchor the drawer to a new lattice position.
        try await kit.reanchor(handle, ReanchorFrame(
            rowID: stored.id, toLattice: .udc("003.000")
        ), now: Self.writeInstant)
        let rows = try await kit.recall(handle, recallAllActive(), now: Self.writeInstant)
        guard let updated = rows.first(where: { $0.id == stored.id }) else {
            Issue.record("reanchored drawer should still appear in active recall")
            return
        }
        #expect(updated.udcCode == "003.000",
                "lattice anchor should reflect the reanchor target")
    }

    // MARK: - caller's instant on the audit row

    /// GENIUSLOCUSKIT_SPEC I-8: mutate, withdraw and reanchor stamp the
    /// caller's `now` on the audit row LocusKit writes. The instant is
    /// later than the capture and carries 250 ms, so its HLC physical time
    /// is exactly 1_800_000_000_250 and a wall-clock stamp would differ.
    @Test
    func lifecycleVerbsStampTheCallersInstantOnTheAuditRow() async throws {
        let verbInstant = Date(timeIntervalSince1970: 1_800_000_000.25)
        let cases: [(name: String, act: @Sendable (GeniusLocusKit, EstateHandle, String) async throws -> Void)] = [
            ("mutate", { try await $0.mutate($1, MutateFrame(rowID: $2, kind: .confirm), now: verbInstant) }),
            ("withdraw", { try await $0.withdraw($1, WithdrawFrame(rowID: $2, reason: "clock"), now: verbInstant) }),
            ("reanchor", { try await $0.reanchor($1, ReanchorFrame(rowID: $2, toLattice: .udc("003.000")), now: verbInstant) }),
        ]
        for row in cases {
            let (kit, handle) = try await openOneEstate()
            let stored = try await kit.capture(handle, captureFrame(content: "\(row.name) clock"), now: Self.writeInstant)
            try await row.act(kit, handle, stored.id)
            let trail = try await kit.estate(for: handle).auditTrail(rowID: stored.id)
            #expect(trail.last?.hlc.physicalTime == 1_800_000_000_250, "\(row.name)")
        }
    }
}
