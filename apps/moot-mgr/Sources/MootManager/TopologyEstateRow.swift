// TopologyEstateRow.swift: one estate row of `GET /api/topology/estates`.

/// One hosted estate on the topology estates wire. A pending row carries no
/// counts: `drawerCount`, `wingCount`, `roomCount`, `communityCount`,
/// `edgeCounts` and `generatedTs` are omitted from the JSON (not null).
public struct TopologyEstateRow: Codable, Sendable, Equatable {
    /// The estate UUID exactly as `GET /api/estates` admin.hosted lists it.
    public let id: String
    /// That row's estate display name.
    public let label: String
    /// True for the first hosted row only.
    public let primary: Bool
    /// True when no countable snapshot was read for the estate.
    public let structurePending: Bool
    public let drawerCount: Int?
    public let wingCount: Int?
    public let roomCount: Int?
    public let communityCount: Int?
    public let edgeCounts: TopologyEdgeCounts?
    public let generatedTs: String?

    /// A row for `entry`: pending when `counts` is nil, else carrying them.
    public init(entry: EstateAdminEntry, primary: Bool, counts: TopologySnapshotCounts?) {
        id = entry.estateUUID
        label = entry.estateName
        self.primary = primary
        structurePending = counts == nil
        drawerCount = counts?.drawerCount
        wingCount = counts?.wingCount
        roomCount = counts?.roomCount
        communityCount = counts?.communityCount
        edgeCounts = counts?.edgeCounts
        generatedTs = counts?.generatedTs
    }
}
