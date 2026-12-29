// TopologyLevelNodeDecode.swift: one stored snapshot node, as the v4 levels read it.

/// The node fields the v4 levels use. Only `id` is required: the Rust governor
/// omits `trust`/`state`/`confidence` on a node with no drawer row and
/// `representative` on an unprojected node, and older snapshots lack the
/// containment fields.
struct TopologyLevelNodeDecode: Decodable, Sendable, Equatable {
    let id: String
    /// 0 for a drawer; a node without one is read as a drawer too.
    let nounType: Int?
    let roomId: String?
    let chestGroupId: String?
    let createdTs: String?
    let lastActiveTs: String?
    let tombstonedTs: String?
    /// A tier word ("normal", "elevated", "restricted", "secret") when present.
    let sensitivity: String?
    let trust: String?
    let state: String?
    let confidence: String?
    let factCount: Int
    let centrality: Double?
    let communityId: Int?
    let representative: Bool
    let udcCode: String?

    /// True when the node is a drawer (`nounType` 0 or absent).
    var isDrawer: Bool { (nounType ?? 0) == 0 }

    private enum CodingKeys: String, CodingKey {
        case id, nounType, roomId, chestGroupId, createdTs, lastActiveTs, tombstonedTs, sensitivity
        case trust, state, confidence, factCount, centrality, communityId, representative, udcCode
    }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        id = try c.decode(String.self, forKey: .id)
        nounType = try c.decodeIfPresent(Int.self, forKey: .nounType)
        roomId = try c.decodeIfPresent(String.self, forKey: .roomId)
        chestGroupId = try c.decodeIfPresent(String.self, forKey: .chestGroupId)
        createdTs = try c.decodeIfPresent(String.self, forKey: .createdTs)
        lastActiveTs = try c.decodeIfPresent(String.self, forKey: .lastActiveTs)
        tombstonedTs = try c.decodeIfPresent(String.self, forKey: .tombstonedTs)
        sensitivity = try c.decodeIfPresent(String.self, forKey: .sensitivity)
        trust = try c.decodeIfPresent(String.self, forKey: .trust)
        state = try c.decodeIfPresent(String.self, forKey: .state)
        confidence = try c.decodeIfPresent(String.self, forKey: .confidence)
        factCount = try c.decodeIfPresent(Int.self, forKey: .factCount) ?? 0
        centrality = try c.decodeIfPresent(Double.self, forKey: .centrality)
        communityId = try c.decodeIfPresent(Int.self, forKey: .communityId)
        representative = try c.decodeIfPresent(Bool.self, forKey: .representative) ?? false
        udcCode = try c.decodeIfPresent(String.self, forKey: .udcCode)
    }
}
