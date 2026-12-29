import Foundation
import Testing
@testable import LocusKit

@Suite("State liveness across all raw values")
struct StateLivenessSweepTests {
    /// Only the four declared Cluster-A states are live in the typed state API.
    @Test
    func stateIsClusterAOverAllRaws() {
        let expected: Set<Int> = [0, 1, 2, 3]
        let observed = Set((0..<64).filter { State(rawValue: $0)?.isClusterA ?? false })
        #expect(observed == expected,
                "observed-only \(observed.subtracting(expected).sorted()), missing \(expected.subtracting(observed).sorted())")
    }

    /// A drawer is currently believed only for the four declared Cluster-A raws.
    @Test
    func drawerIsCurrentlyBelievedOverAllRaws() {
        let expected: Set<Int> = [0, 1, 2, 3]
        let observed = Set((0..<64).filter { raw in
            Drawer(content: "sweep body", parentNodeId: "sweep-node", addedBy: "sweep",
                   filedAt: Date(timeIntervalSince1970: 1_800_000_000), embeddingModelID: "sweep-model",
                   adjectiveBitmap: Int64(raw)).isCurrentlyBelieved
        })
        #expect(observed == expected,
                "observed-only \(observed.subtracting(expected).sorted()), missing \(expected.subtracting(observed).sorted())")
    }
}
