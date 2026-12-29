// TopologySnapshotContainer.swift
//
// One wing or room of the topology snapshot payload (`TopologySnapshotPayload`).

/// A wing or a room on the topology wire. `hidden` (`isHidden`) and `name`
/// (`displayName`) are GLK's `EstateTreeNode` values as given;
/// `liveDrawerCount` is counted from the snapshot's drawer rows
/// (`TopologyContainment`). `wingId` is set for rooms only; `wingId` and `name`
/// are absent from the JSON when nil.
struct TopologySnapshotContainer: Codable, Sendable, Equatable {
    let id: String
    let wingId: String?
    let liveDrawerCount: Int
    let hidden: Bool
    let name: String?

    private enum CodingKeys: String, CodingKey {
        case id, wingId, liveDrawerCount, hidden, name
    }

    func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(id, forKey: .id)
        try c.encodeIfPresent(wingId, forKey: .wingId)
        try c.encode(liveDrawerCount, forKey: .liveDrawerCount)
        try c.encode(hidden, forKey: .hidden)
        try c.encodeIfPresent(name, forKey: .name)
    }
}
