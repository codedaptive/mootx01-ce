// DeclaredStateLivenessSweepTests.swift
//
// Declared-state liveness sweeps for composed revisions and derivation sync
// (the derivation sync sweep is in DeclaredStateSweepOutboundTests.swift).
// Every state raw 0..<64 is run through the path production uses, and the
// observed raw set is compared with the contract set in one #expect, so a failure
// message names the raws that disagree in both directions.
//
// The contract sets are literals here, not read from LocusKit's DeclaredStateRaws,
// so a drift in that table is caught instead of echoed:
//   A   = {0,1,2,3}              Cluster A, currently believed (State.isClusterA)
//   A16 = A + {16}               fact-extraction source: believed plus superseded
//   D   = {0,1,2,3,16,17,18,19}  declared states (cluster A and cluster B)
// The fact-extraction source set is also shared by the publication,
// qualification, coverage and receiver sweeps.

import Foundation
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing

/// The contract sets for the declared-state sweeps.
enum DeclaredStateSweepContract {
    /// Cluster A: active, pending, contested, accepted.
    static let clusterA: Set<Int> = [0, 1, 2, 3]
    /// Fact-extraction source: cluster A plus superseded (16).
    static let factExtractionSource: Set<Int> = [0, 1, 2, 3, 16]
    /// Declared states: cluster A, superseded, decayed, withdrawn, expired.
    static let declared: Set<Int> = [0, 1, 2, 3, 16, 17, 18, 19]

    /// Renders a disagreement as "observed-only [...], missing [...]".
    static func diff(_ observed: Set<Int>, _ expected: Set<Int>) -> String {
        "observed-only \(observed.subtracting(expected).sorted()), missing \(expected.subtracting(observed).sorted())"
    }
}


// MARK: - G4: composed revision liveness

/// G4 drives the public `ComposedRecallOperators.applyRevisions` with the
/// operator-level row type. Raw 16 is the superseded member; the other row is
/// the candidate whose raw is swept.
@Suite("G4 composed revision liveness")
struct DeclaredStateSweepComposedRevisionTests {
    private func unit(_ id: String) -> ComposedUnit {
        ComposedUnit(members: [
            ComposedRow(id: id, eventTime: Date(timeIntervalSince1970: 0), wing: "sweep-wing", room: "sweep-room"),
        ])
    }

    /// A superseded member is replaced by a living member of the same lineage.
    /// Sweeping the candidate's raw shows which raws count as living.
    @Test("G4: a living candidate in the same lineage admits exactly cluster A")
    func livingCandidateSweep() {
        var observed = Set<Int>()
        for raw in 0..<64 {
            let units = [unit("old"), unit("new")]
            let rows = [
                ComposedRevisionRow(id: "old", lineage: "L", stateRaw: 16),
                ComposedRevisionRow(id: "new", lineage: "L", stateRaw: raw),
            ]
            let revised = ComposedRecallOperators.applyRevisions(units, supersedes: [], drawers: rows)
            #expect(revised[1].replacedBy == nil, "raw \(raw): the candidate is never the replaced unit")
            if revised[0].replacedBy == 1 {
                observed.insert(raw)
            }
        }
        #expect(observed == DeclaredStateSweepContract.clusterA,
                "\(DeclaredStateSweepContract.diff(observed, DeclaredStateSweepContract.clusterA))")
    }

    /// Only raw 16 is the superseded role. Each swept raw is the member that
    /// would be replaced, with a living partner (raw 0) in the same lineage.
    @Test("G4: only raw 16 takes the superseded role")
    func onlySupersededRawTakesPart() {
        var observed = Set<Int>()
        for raw in 0..<64 {
            let units = [unit("old"), unit("living")]
            let rows = [
                ComposedRevisionRow(id: "old", lineage: "L", stateRaw: raw),
                ComposedRevisionRow(id: "living", lineage: "L", stateRaw: 0),
            ]
            let revised = ComposedRecallOperators.applyRevisions(units, supersedes: [], drawers: rows)
            if revised[0].replacedBy == 1 {
                observed.insert(raw)
            }
        }
        #expect(observed == [16], "\(DeclaredStateSweepContract.diff(observed, [16]))")
    }
}
