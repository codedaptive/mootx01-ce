import Foundation
import Testing
@testable import MootManager

@Suite struct TopologySnapshotCountsTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let name: String
        let json: String
        let counts: TopologySnapshotCounts?
        var testDescription: String { name }
    }

    @Test(arguments: [
        Row(name: "counts every kind",
            json: #"""
            {"nodes":[{"nounType":0,"id":"x"},{"nounType":0},{"nounType":0},{"nounType":1},{}],
             "communities":[{"id":1},{"id":2}],
             "edges":[{"edgeType":"tunnel"},{"edgeType":"tunnel"},{"edgeType":"kgFact"},
                      {"edgeType":"nmf_bond"},{"edgeType":"association"},{}],
             "wings":[{"id":"w"},{}],"rooms":[{"id":"r","wingId":"w"},{},"x"],
             "structurePending":false,"generatedTs":"2026-07-09T00:00:00Z","folds":[{"k":1}]}
            """#,
            counts: TopologySnapshotCounts(drawerCount: 3, wingCount: 2, roomCount: 3, communityCount: 2,
                edgeCounts: TopologyEdgeCounts(tunnel: 2, kgFact: 1, lattice: 1),
                generatedTs: "2026-07-09T00:00:00Z")),
        Row(name: "no communities, wings, rooms or generatedTs",
            json: #"{"nodes":[{"nounType":0}],"edges":[{"edgeType":"nmf_bond"},{"edgeType":"nmf_bond"}],"structurePending":false}"#,
            counts: TopologySnapshotCounts(drawerCount: 1, wingCount: 0, roomCount: 0, communityCount: 0,
                edgeCounts: TopologyEdgeCounts(tunnel: 0, kgFact: 0, lattice: 2), generatedTs: nil)),
        Row(name: "empty graph",
            json: #"{"nodes":[],"edges":[],"communities":[],"wings":[],"rooms":[],"structurePending":false,"generatedTs":"2026-01-01T00:00:00Z"}"#,
            counts: TopologySnapshotCounts(drawerCount: 0, wingCount: 0, roomCount: 0, communityCount: 0,
                edgeCounts: TopologyEdgeCounts(tunnel: 0, kgFact: 0, lattice: 0),
                generatedTs: "2026-01-01T00:00:00Z")),
        Row(name: "structurePending null is not pending",
            json: #"{"structurePending":null,"nodes":[{"nounType":0}],"edges":[{"edgeType":"kgFact"}]}"#,
            counts: TopologySnapshotCounts(drawerCount: 1, wingCount: 0, roomCount: 0, communityCount: 0,
                edgeCounts: TopologyEdgeCounts(tunnel: 0, kgFact: 1, lattice: 0), generatedTs: nil)),
        Row(name: "structure pending",
            json: #"{"structurePending":true,"nodes":[{"nounType":0}],"communities":[{}],"edges":[],"generatedTs":"2026-07-09T00:00:00Z"}"#,
            counts: nil),
        Row(name: "not JSON", json: "not json", counts: nil),
        Row(name: "array", json: "[]", counts: nil),
        Row(name: "no nodes", json: #"{"edges":[],"structurePending":false}"#, counts: nil),
        Row(name: "no edges", json: #"{"nodes":[],"structurePending":false}"#, counts: nil),
    ])
    func read(row: Row) {
        #expect(TopologySnapshotCounts.read(Data(row.json.utf8)) == row.counts)
    }
}
