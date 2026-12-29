// TopologySnapshotCounts.swift: the counts `/api/topology/estates` reads from one stored topology snapshot.

import Foundation

/// What one estate's stored topology snapshot counts: drawers, wings, rooms,
/// communities and edges by kind, with the snapshot's own timestamp.
public struct TopologySnapshotCounts: Sendable, Equatable {
    /// Nodes whose `nounType` is 0 (drawers).
    public let drawerCount: Int
    /// The length of the snapshot's `wings` array; 0 when absent.
    public let wingCount: Int
    /// The length of the snapshot's `rooms` array; 0 when absent.
    public let roomCount: Int
    /// The length of the snapshot's `communities` array; 0 when absent.
    public let communityCount: Int
    public let edgeCounts: TopologyEdgeCounts
    /// The snapshot's `generatedTs`; nil when the snapshot has none.
    public let generatedTs: String?

    public init(drawerCount: Int, wingCount: Int, roomCount: Int, communityCount: Int,
                edgeCounts: TopologyEdgeCounts, generatedTs: String?) {
        self.drawerCount = drawerCount
        self.wingCount = wingCount
        self.roomCount = roomCount
        self.communityCount = communityCount
        self.edgeCounts = edgeCounts
        self.generatedTs = generatedTs
    }

    /// Read the counts from a stored snapshot's bytes, decoding only the fields
    /// counted (never the full graph payload).
    ///
    /// - Returns: nil when the bytes do not decode (`nodes` and `edges` are
    ///   required) or the snapshot says `"structurePending": true`.
    public static func read(_ data: Data) -> TopologySnapshotCounts? {
        guard let snapshot = try? JSONDecoder().decode(CountedSnapshot.self, from: data),
              snapshot.structurePending != true
        else { return nil }
        return TopologySnapshotCounts(
            drawerCount: snapshot.nodes.filter { $0.nounType == 0 }.count,
            wingCount: snapshot.wings?.count ?? 0,
            roomCount: snapshot.rooms?.count ?? 0,
            communityCount: snapshot.communities?.count ?? 0,
            edgeCounts: TopologyEdgeCounts(edgeTypes: snapshot.edges.map(\.edgeType)),
            generatedTs: snapshot.generatedTs)
    }
}

/// The counted fields of a stored snapshot. Every other field is skipped.
private struct CountedSnapshot: Decodable {
    struct Node: Decodable { let nounType: Int? }
    struct Edge: Decodable { let edgeType: String? }
    /// Any JSON value, read only to be counted.
    struct Skipped: Decodable { init(from decoder: Decoder) {} }

    let nodes: [Node]
    let edges: [Edge]
    let communities: [Skipped]?
    let wings: [Skipped]?
    let rooms: [Skipped]?
    let structurePending: Bool?
    let generatedTs: String?
}
