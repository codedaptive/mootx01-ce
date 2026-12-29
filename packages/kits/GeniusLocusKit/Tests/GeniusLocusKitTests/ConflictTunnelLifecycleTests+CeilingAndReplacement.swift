// ConflictTunnelLifecycleTests+CeilingAndReplacement.swift
// ConflictTunnelLifecycleTests: the sensitivity ceiling, explicit replacement (F22) and the caller filing instant (suite declared in ConflictTunnelLifecycleTests.swift).

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateML
@testable import GeniusLocusKit

extension ConflictTunnelLifecycleTests {

    // MARK: - Sensitivity ceiling (Codex a21d636037ac81918d5c1b791b6fe210)

    /// A proven contradiction between two RESTRICTED drawers produces no
    /// proposal and no returned id, and persists no tunnel. The sweep
    /// still PROVES the pair — the ceiling gates the write, not the
    /// proving — and the skip is counted as a ceiling skip, never folded
    /// into the dedup `suppressed` tally.
    @Test func restrictedPairIsNeverProposed() async throws {
        let (report, persisted) = try await proposeForPair(
            owner: "tunnel-ceiling-restricted", .restricted, .restricted)
        #expect(report.sweep.counts.provenContradiction == 1)
        #expect(report.proposedTunnelIDs.isEmpty)
        #expect(report.ceilingSkipped == 1)
        #expect(report.suppressed == 0)
        #expect(persisted == 0)
    }

    /// Same for SECRET — the tier above restricted is not a special case,
    /// it is the same raw comparison.
    @Test func secretPairIsNeverProposed() async throws {
        let (report, persisted) = try await proposeForPair(
            owner: "tunnel-ceiling-secret", .secret, .secret)
        #expect(report.sweep.counts.provenContradiction == 1)
        #expect(report.proposedTunnelIDs.isEmpty)
        #expect(report.ceilingSkipped == 1)
        #expect(report.suppressed == 0)
        #expect(persisted == 0)
    }

    /// The MAX rule: the ceiling is the MORE sensitive endpoint, so one
    /// normal endpoint does not rescue a restricted counterpart.
    @Test func mixedNormalRestrictedPairIsNeverProposed() async throws {
        let (report, persisted) = try await proposeForPair(
            owner: "tunnel-ceiling-mixed", .normal, .restricted)
        #expect(report.sweep.counts.provenContradiction == 1)
        #expect(report.proposedTunnelIDs.isEmpty)
        #expect(report.ceilingSkipped == 1)
        #expect(persisted == 0)
    }

    /// The gate must not over-filter. Elevated is INSIDE the mineable
    /// Normal tier (normal + elevated), so a normal/elevated pair still
    /// proposes exactly one tunnel.
    @Test func normalElevatedPairStillProposes() async throws {
        let (report, persisted) = try await proposeForPair(
            owner: "tunnel-ceiling-elevated", .normal, .elevated)
        #expect(report.sweep.counts.provenContradiction == 1)
        #expect(report.proposedTunnelIDs.count == 1)
        #expect(report.ceilingSkipped == 0)
        #expect(report.suppressed == 0)
        #expect(persisted == 1)
    }

    /// F22 — a later `Replaces decision` transcript files an ACTIVE
    /// supersedes tunnel; the next sweep reads the pair as
    /// HistoricalSuccession, and proposals stop.
    @Test func f22ExplicitReplacementBecomesHistorical() async throws {
        let (kit, handle, _) = try await openEstate(owner: "tunnel-f22")
        let (_, first) = try await fileTranscript(kit, handle,
            content: "Monday meeting.",
            transcript: "Decision: project-phoenix.launch_date = 2026-09-15")
        let originalFactID = try #require(first.filedFactIDs.first)
        let (_, second) = try await fileTranscript(kit, handle,
            content: "Thursday meeting.",
            transcript: "Replaces decision \(originalFactID): "
                + "project-phoenix.launch_date = 2026-10-01")
        let (filed, unresolved) = try await kit.fileSupersessions(
            in: handle, report: second, now: Self.now)
        #expect(filed.count == 1)
        #expect(unresolved.isEmpty)

        let sweep = try await kit.conflictProjectionSweep(in: handle)
        #expect(sweep.counts.provenContradiction == 0)
        #expect(sweep.counts.historicalSuccession == 1)
        let proposals = try await kit.proposeConflictTunnels(in: handle, now: Self.now)
        #expect(proposals.proposedTunnelIDs.isEmpty)

        // An unknown replaced-fact id is reported unresolved, not filed.
        let (_, ghost) = try await fileTranscript(kit, handle,
            content: "Friday meeting.",
            transcript: "Replaces decision no-such-fact: "
                + "project-altair.launch_date = 2026-12-01")
        let (ghostFiled, ghostUnresolved) = try await kit.fileSupersessions(
            in: handle, report: ghost, now: Self.now)
        #expect(ghostFiled.isEmpty)
        #expect(ghostUnresolved == ["no-such-fact"])
    }

    // MARK: - Caller filing instant

    /// The instant the proposal tests file at, distinct from `now` (the
    /// drawers' and facts' clock) so a filing that ignores it is visible.
    static let fileInstant = Date(timeIntervalSince1970: 1_700_086_400)

    /// The sweep files its proposed tunnel at the pass's `now`.
    @Test func sweepProposalStampsCallerInstant() async throws {
        let (kit, handle, estate) = try await openEstate(owner: "tunnel-sweep-clock")
        try await fileTranscript(kit, handle, content: "Monday meeting.",
            transcript: "Decision: project-phoenix.launch_date = 2026-09-15")
        try await fileTranscript(kit, handle, content: "Thursday meeting.",
            transcript: "Decision: project-phoenix.launch_date = 2026-10-01")

        let report = try await kit.proposeConflictTunnels(in: handle, now: Self.fileInstant)
        let id = try #require(report.proposedTunnelIDs.first)
        let tunnel = try #require(try await estate.getTunnel(id: id))
        #expect(tunnel.filedAt == Self.fileInstant)
    }
}
