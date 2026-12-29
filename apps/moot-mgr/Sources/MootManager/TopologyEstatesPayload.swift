// TopologyEstatesPayload.swift: the `GET /api/topology/estates` body (wire shape topology-v4).

/// `{"wireShape":"topology-v4","estates":[TopologyEstateRow...]}`: one row per
/// hosted estate, in hosted order, the first marked primary. Carries only ids,
/// the estate display name, counts and timestamps.
public struct TopologyEstatesPayload: Codable, Sendable, Equatable {
    /// The wire shape tag the dashboard and Mootx01-App check.
    public static let wireShapeV4 = "topology-v4"

    public let wireShape: String
    public let estates: [TopologyEstateRow]

    /// Build the rows from the hosted entries in order, each with its snapshot
    /// counts (nil: the row is pending).
    public init(hosted: [(entry: EstateAdminEntry, counts: TopologySnapshotCounts?)]) {
        wireShape = Self.wireShapeV4
        estates = hosted.enumerated().map { index, row in
            TopologyEstateRow(entry: row.entry, primary: index == 0, counts: row.counts)
        }
    }
}
