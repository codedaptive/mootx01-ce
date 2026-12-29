// ConflictProjectionSweepTests+PureCore.swift
// ConflictProjectionSweepTests: the pure-core cases that mirror the Rust module tests (suite declared in ConflictProjectionSweepTests.swift).

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateML
@testable import GeniusLocusKit

extension ConflictProjectionSweepTests {
    // MARK: - Pure core (mirrors the Rust module tests)

    /// Planted shape: same coordinate, different enum values, same event
    /// time → proven: 1 with full finding detail.
    @Test func plantedShapeIsProven() {
        let report = ConflictSweepCore.run(
            facts: [
                Self.fact("f1", "Sarah Chen C0", "Acme Robotics", "d1"),
                Self.fact("f2", "Sarah Chen C0", "Beta Corp", "d2"),
            ],
            eventTimeSecondsBySourceDrawer: ["d1": 500, "d2": 500],
            // Real tiers, not arbitrary integers: only a defined tier
            // exercises the ceiling the proposal loop compares against.
            sensitivityRawBySourceDrawer: [
                "d1": AdjectiveSensitivity.normal.rawValue,
                "d2": AdjectiveSensitivity.restricted.rawValue,
            ],
            acceptedSupersessionPairs: [],
            registry: .v01)
        #expect(report.pairsEvaluated == 1)
        #expect(report.counts.provenContradiction == 1)
        #expect(report.proven.count == 1)
        let finding = try! #require(report.proven.first)
        #expect(finding.outcome.kind == .provenContradiction)
        // Ceiling is the MAX over both axes of both endpoints. These
        // facts carry no adjective bitmap, so both read Normal and the
        // more sensitive DRAWER — d2's restricted tier — is what wins.
        #expect(finding.sensitivityCeilingRaw == AdjectiveSensitivity.restricted.rawValue)
        // And that is above the ceiling the proposal loop enforces, so
        // this finding is provable but not proposable.
        #expect(finding.sensitivityCeilingRaw > AdjectiveSensitivity.elevated.rawValue)
        #expect(finding.outcome.sourceDrawerIDs == ["d1", "d2"])
    }

    /// F06 — an accepted supersedes tunnel between the source drawers
    /// converts the same pair to HistoricalSuccession.
    @Test func f06AcceptedSupersessionIsHistorical() {
        let report = ConflictSweepCore.run(
            facts: [
                Self.fact("f1", "Sarah Chen C0", "Acme Robotics", "d1"),
                Self.fact("f2", "Sarah Chen C0", "Beta Corp", "d2"),
            ],
            eventTimeSecondsBySourceDrawer: ["d1": 500, "d2": 500],
            sensitivityRawBySourceDrawer: [:],
            // Insertion order must not matter — pairKey canonicalizes.
            acceptedSupersessionPairs: [GeniusLocusKit.pairKey("d2", "d1")],
            registry: .v01)
        #expect(report.counts.provenContradiction == 0)
        #expect(report.counts.historicalSuccession == 1)
        #expect(report.historical.first?.outcome.kind == .historicalSuccession)
    }

    /// F20 at sweep level — reversing fact order changes nothing about
    /// the result identities.
    @Test func f20FactOrderCannotChangeResultIDs() {
        let a = Self.fact("f1", "Sarah Chen C0", "Acme Robotics", "d1")
        let b = Self.fact("f2", "Sarah Chen C0", "Beta Corp", "d2")
        let times: [String: Int64] = ["d1": 500, "d2": 500]
        let fwd = ConflictSweepCore.run(
            facts: [a, b], eventTimeSecondsBySourceDrawer: times,
            sensitivityRawBySourceDrawer: [:], acceptedSupersessionPairs: [],
            registry: .v01)
        let rev = ConflictSweepCore.run(
            facts: [b, a], eventTimeSecondsBySourceDrawer: times,
            sensitivityRawBySourceDrawer: [:], acceptedSupersessionPairs: [],
            registry: .v01)
        #expect(fwd.proven.count == 1)
        #expect(rev.proven.count == 1)
        #expect(fwd.proven.first?.outcome.resultID == rev.proven.first?.outcome.resultID)
    }

    /// Mixed outcomes tally into the additive count lines; agreement and
    /// unknown-vs-known review are counted, not detailed.
    @Test func mixedOutcomesTally() {
        let report = ConflictSweepCore.run(
            facts: [
                // Agreement pair (same value, different drawers).
                Self.fact("f1", "Sarah Chen C0", "Acme Robotics", "d1"),
                Self.fact("f2", "Sarah Chen C0", "Acme Robotics", "d2"),
                // Candidate-review pair (known vs unknown validity).
                Self.fact("f3", "Noor Haddad C1", "Beta Corp", "d3"),
                Self.fact("f4", "Noor Haddad C1", "Vireo Systems", "d4"),
            ],
            // d4 has no event time → unknown validity → review.
            eventTimeSecondsBySourceDrawer: ["d1": 500, "d2": 500, "d3": 500],
            sensitivityRawBySourceDrawer: [:],
            acceptedSupersessionPairs: [],
            registry: .v01)
        #expect(report.pairsEvaluated == 2)
        #expect(report.counts.agreement == 1)
        #expect(report.counts.candidateReview == 1)
        #expect(report.counts.provenContradiction == 0)
        #expect(report.proven.isEmpty)
    }

    /// Trap 2 — an endpoint whose sensitivity could not be resolved
    /// yields the MAXIMUM ceiling, not `.normal`. That is the value the
    /// proposal gate reads, so a hydration gap can no longer produce a
    /// proposal for a row of unknown sensitivity.
    ///
    /// Asserted at the pure core rather than end-to-end on purpose: in the
    /// estate seam a drawer that fails to hydrate also fails the proposal
    /// loop's endpoint-resolution guard, so an end-to-end test would pass
    /// for the wrong reason and could not distinguish a fail-closed
    /// ceiling from a fail-open one.
    @Test func unresolvedEndpointSensitivityFailsClosed() {
        let facts = [
            Self.fact("f1", "Sarah Chen C0", "Acme Robotics", "d1"),
            Self.fact("f2", "Sarah Chen C0", "Beta Corp", "d2"),
        ]
        let times: [String: Int64] = ["d1": 500, "d2": 500]
        let secretRaw = AdjectiveSensitivity.secret.rawValue

        // Neither endpoint resolvable.
        let both = ConflictSweepCore.run(
            facts: facts, eventTimeSecondsBySourceDrawer: times,
            sensitivityRawBySourceDrawer: [:],
            acceptedSupersessionPairs: [], registry: .v01)
        #expect(both.proven.count == 1)
        #expect(both.proven.first?.sensitivityCeilingRaw == secretRaw)

        // One resolvable NORMAL endpoint must not pull the ceiling down —
        // the unresolved side still dominates the MAX.
        let one = ConflictSweepCore.run(
            facts: facts, eventTimeSecondsBySourceDrawer: times,
            sensitivityRawBySourceDrawer: ["d1": AdjectiveSensitivity.normal.rawValue],
            acceptedSupersessionPairs: [], registry: .v01)
        #expect(one.proven.first?.sensitivityCeilingRaw == secretRaw)
        #expect((one.proven.first?.sensitivityCeilingRaw ?? 0)
                > AdjectiveSensitivity.elevated.rawValue)
    }
}
