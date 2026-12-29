// TopologyLevelPayload.swift: the `GET /api/graph?level=wings|wing|room` body (wire shape topology-v4).

/// The v4 level envelope. Encoded with sorted keys (`APIJSON.encode`); absent
/// keys (`focus` on `wings`, `generatedTs` when none) are omitted, never null.
/// Carries ids, counts, timestamps and words, and a container's name only when
/// that container is not hidden.
struct TopologyLevelPayload: Encodable, Sendable, Equatable {
    var wireShape = TopologyEstatesPayload.wireShapeV4
    let level: String
    let focus: String?
    /// The `estate` query value, or "all" when absent or empty.
    let estate: String
    let structurePending: Bool
    let generatedTs: String?
    /// Every drawer node in the snapshot (`nounType` 0 or absent), placed or not.
    let totalDrawerCount: Int
    /// True when a budget cut rooms' bridges, drawers or edges.
    var truncated = false
    var wings: [TopologyWireWing] = []
    var rooms: [TopologyWireRoom] = []
    var chestGroups: [TopologyWireChestGroup] = []
    var drawers: [TopologyWireDrawer] = []
    var edges: [TopologyWireEdge] = []
    var wingBridges: [TopologyWireBridge] = []
    var roomBridges: [TopologyWireBridge] = []

    /// An envelope with every array empty: pending (no snapshot) when
    /// `snapshot` is nil, else carrying the snapshot's `generatedTs` and
    /// drawer total.
    init(level: TopologyLevel, estate: String, snapshot: TopologyLevelSnapshot?) {
        self.level = level.name
        focus = level.focus
        self.estate = estate
        structurePending = snapshot == nil
        generatedTs = snapshot?.generatedTs
        totalDrawerCount = snapshot?.nodes.filter(\.isDrawer).count ?? 0
    }
}
