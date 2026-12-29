// TopologyLevelSnapshot.swift: a stored topology snapshot, as the v4 levels read it.

import Foundation

/// The parts of a stored topology snapshot the v4 levels serve. The containers
/// come in GLK tree pre-order; a snapshot older than the containment fields has
/// none, and every drawer in it is placed nowhere.
struct TopologyLevelSnapshot: Decodable, Sendable, Equatable {
    let nodes: [TopologyLevelNodeDecode]
    let edges: [TopologyLevelEdgeDecode]
    let wings: [TopologyLevelContainerDecode]
    let rooms: [TopologyLevelContainerDecode]
    let chestGroups: [TopologyLevelContainerDecode]
    let generatedTs: String?
    let structurePending: Bool

    private enum CodingKeys: String, CodingKey {
        case nodes, edges, wings, rooms, chestGroups, generatedTs, structurePending
    }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        nodes = try c.decode([TopologyLevelNodeDecode].self, forKey: .nodes)
        edges = try c.decode([TopologyLevelEdgeDecode].self, forKey: .edges)
        wings = try c.decodeIfPresent([TopologyLevelContainerDecode].self, forKey: .wings) ?? []
        rooms = try c.decodeIfPresent([TopologyLevelContainerDecode].self, forKey: .rooms) ?? []
        chestGroups = try c.decodeIfPresent([TopologyLevelContainerDecode].self, forKey: .chestGroups) ?? []
        generatedTs = try c.decodeIfPresent(String.self, forKey: .generatedTs)
        structurePending = try c.decodeIfPresent(Bool.self, forKey: .structurePending) ?? false
    }

    /// Read stored snapshot bytes.
    ///
    /// - Returns: nil when the bytes do not decode (`nodes` and `edges` are
    ///   required, as are a node's `id`, an edge's `source`, `target` and
    ///   `edgeType`, and a container's `id`) or the snapshot says `"structurePending": true`: the level is
    ///   then served pending.
    static func read(_ data: Data) -> TopologyLevelSnapshot? {
        guard let snapshot = try? JSONDecoder().decode(TopologyLevelSnapshot.self, from: data),
              !snapshot.structurePending
        else { return nil }
        return snapshot
    }
}
