// TopologyLevelContainerDecode.swift: one stored snapshot wing, room or chest group, as the v4 levels read it.

/// A wing (`wingId` and `roomId` absent), a room (`wingId`) or a chest group
/// (`roomId`). GLK sets `hidden` when no live drawer under the container is
/// bulk-exportable, and then writes no `name`. Only `id` is required: a
/// container without one fails the whole snapshot's decode, which is then
/// served pending, as a node without one is. Every other field defaults when
/// absent.
struct TopologyLevelContainerDecode: Decodable, Sendable, Equatable {
    let id: String
    let wingId: String?
    let roomId: String?
    /// 0 when absent.
    let liveDrawerCount: Int
    /// True when absent: a name never leaks by omission (fail closed).
    let hidden: Bool
    let name: String?

    /// The container's `name`, and nil when it is hidden even if the snapshot
    /// carries a name (R-354).
    var label: String? { hidden ? nil : name }

    private enum CodingKeys: String, CodingKey {
        case id, wingId, roomId, liveDrawerCount, hidden, name
    }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        id = try c.decode(String.self, forKey: .id)
        wingId = try c.decodeIfPresent(String.self, forKey: .wingId)
        roomId = try c.decodeIfPresent(String.self, forKey: .roomId)
        liveDrawerCount = try c.decodeIfPresent(Int.self, forKey: .liveDrawerCount) ?? 0
        hidden = try c.decodeIfPresent(Bool.self, forKey: .hidden) ?? true
        name = try c.decodeIfPresent(String.self, forKey: .name)
    }
}
