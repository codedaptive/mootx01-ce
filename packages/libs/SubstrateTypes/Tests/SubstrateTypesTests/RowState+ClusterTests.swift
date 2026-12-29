// RowState+ClusterTests.swift

import Foundation
import Testing
@testable import SubstrateTypes

extension RowStateTests {

    @Test("public RowState.cluster matches the (raw>>4)&0x3 partition for every state")
    func publicClusterAccessorMatchesShiftAndMask() {
        // The public accessor must equal the canonical shift-and-mask for
        // every defined state — no hand-rolled boundary may diverge from it.
        for s in RowState.allCases {
            let expected = RowStateCluster(rawValue: (s.rawValue >> 4) & 0x3)!
            #expect(s.cluster == expected)
        }
        // Cluster A is the believed/active partition; B and C are retired.
        for s in [RowState.active, .pending, .contested, .accepted] {
            #expect(s.cluster == .a)
            #expect(s.isActiveCluster)
        }
        for s in [RowState.superseded, .decayed, .withdrawn, .expired] {
            #expect(s.cluster == .b)
            #expect(!s.isActiveCluster)
        }
        for s in [RowState.rejected, .tombstoned] {
            #expect(s.cluster == .c)
            #expect(!s.isActiveCluster)
        }
    }

    @Test("cluster(ofRawState:) classifies every defined raw and nils every gap raw")
    func clusterOfRawStateCoversAllRaws() {
        // Across the ENTIRE 6-bit state field (0...63), the classifier must
        // return the automaton's cluster for the ten defined states and nil
        // for every undefined gap raw (4–15, 20–31, 34–63). A future state
        // added to a defined cluster will classify correctly; an undefined
        // raw is explicitly nil, never silently mis-bucketed as "active".
        let defined: Set<UInt8> = Set(RowState.allCases.map(\.rawValue))
        for raw in UInt8(0)...UInt8(63) {
            let got = RowState.cluster(ofRawState: raw)
            if let state = RowState(rawValue: raw) {
                #expect(defined.contains(raw))
                #expect(got == state.cluster)
            } else {
                #expect(!defined.contains(raw))
                #expect(got == nil, "gap raw \(raw) must classify as nil, not a cluster")
            }
        }
    }

    @Test("activeClusterUpperBoundRaw == cluster-B floor and a `< bound` predicate matches the automaton for every defined raw")
    func activeBoundaryMatchesClusterForDefinedRaws() {
        // The named boundary is the cluster-B floor (superseded == 16),
        // not a bare magic number. Storage predicates can't call
        // cluster(ofRawState:), so they filter `g_state_cluster < bound`;
        // this pins that predicate to the same automaton boundary.
        #expect(RowState.activeClusterUpperBoundRaw == 16)
        #expect(RowState.activeClusterUpperBoundRaw == RowState.superseded.rawValue)
        for raw in UInt8(0)...UInt8(63) {
            guard let cluster = RowState.cluster(ofRawState: raw) else { continue }
            let predicate = raw < RowState.activeClusterUpperBoundRaw
            #expect(
                predicate == cluster.isActive,
                "defined raw \(raw): storage predicate (< \(RowState.activeClusterUpperBoundRaw)) must match automaton active-cluster")
        }
    }
}
