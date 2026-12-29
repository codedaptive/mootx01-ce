// StandingSignalSchedulerTests+ProposalKind.swift
// StandingSignalSchedulerTests: ProposalKind raw-value and Codable round trips (suite declared in StandingSignalSchedulerTests.swift).

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

// `ProposalKind` is declared in BOTH LocusKit (Int-backed, in
// ProposalOperational.swift) and GeniusLocusKit (string-backed Brain-layer
// taxonomy, in Brain/ProposalKind.swift). This test imports both modules,
// so the bare name is ambiguous. Every `ProposalKind` reference in this
// file is the GLK Brain-layer enum — its cases (`.amend`, `.testPropose`,
// `.other(String)`, …) exist only on the GLK type.
//
// A `GeniusLocusKit.ProposalKind` qualifier does NOT work: the module name
// is shadowed by the same-named `GeniusLocusKit` actor, so the qualifier
// resolves to the actor and fails. The correct disambiguator is a SCOPED
// import of the exact enum — a single-declaration import takes name-lookup
// priority, so the bare `ProposalKind` in this file binds to the GLK enum.
import enum GeniusLocusKit.ProposalKind

extension StandingSignalSchedulerTests {
    // MARK: - ProposalKind round-trip (NK-1b)

    /// Every named ProposalKind case round-trips through rawValue →
    /// init(rawValue:) back to the same case. The `other` escape hatch
    /// also round-trips so unknown labels survive a persistence cycle.
    @Test
    func proposalKindRawValueRoundTrip() {
        let cases: [(ProposalKind, String)] = [
            (.byReferenceDrift,   "by_reference_drift"),
            (.tournamentUpdate,   "tournament_update"),
            (.miningPattern,      "mining_pattern"),
            (.disciplineViolation, "discipline_violation"),
            (.mutateCandidate,    "mutate_candidate"),
            (.amend,              "amend"),
            (.testPropose,        "test_propose"),
            (.other("custom_label"), "custom_label"),
        ]
        for (kind, expectedRaw) in cases {
            #expect(kind.rawValue == expectedRaw,
                "rawValue for \(kind) should be \(expectedRaw)")
            let decoded = ProposalKind(rawValue: expectedRaw)
            #expect(decoded == kind,
                "round-trip failed for \(expectedRaw)")
        }
    }

    /// Unknown labels map to `.other(rawValue)` and preserve their
    /// content verbatim through the round-trip.
    @Test
    func proposalKindUnknownLabelMapsToOther() {
        let unknown = ProposalKind(rawValue: "future_label")
        if case .other(let s) = unknown {
            #expect(s == "future_label")
        } else {
            Issue.record("expected .other for unknown label, got \(unknown)")
        }
    }

    /// Codable round-trip: JSON encode → decode produces the same
    /// value. Verifies the single-value string container shape Swift
    /// uses matches what the Rust port's raw_value()/from_raw() contract
    /// produces.
    @Test
    func proposalKindCodableRoundTrip() throws {
        let kinds: [ProposalKind] = [
            .byReferenceDrift, .tournamentUpdate, .miningPattern,
            .disciplineViolation, .mutateCandidate, .amend, .testPropose,
            .other("future"),
        ]
        let encoder = JSONEncoder()
        let decoder = JSONDecoder()
        for kind in kinds {
            let data = try encoder.encode(kind)
            let decoded = try decoder.decode(ProposalKind.self, from: data)
            #expect(decoded == kind, "Codable round-trip failed for \(kind)")
        }
    }
}
