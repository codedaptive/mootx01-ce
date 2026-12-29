import SubstrateTypes

/// Codable wrapper for SubstrateTypes.HLC. It encodes the three HLC fields
/// by name, not the 8-byte packed UInt64, so the JSON matches the Rust port's
/// PackedHLC.
public struct PackedHLC: Sendable, Codable, Hashable {
    public let physicalTime: Int64
    public let logicalCount: Int32
    public let nodeID: Int32

    /// Explicit CodingKeys documenting the cross-port JSON contract.
    /// Rust serde renames match these exact strings.
    private enum CodingKeys: String, CodingKey {
        case physicalTime, logicalCount, nodeID
    }

    public init(_ hlc: HLC) {
        self.physicalTime = hlc.physicalTime
        self.logicalCount = hlc.logicalCount
        self.nodeID = hlc.nodeID
    }

    public var asHLC: HLC {
        HLC(physicalTime: physicalTime, logicalCount: logicalCount, nodeID: nodeID)
    }
}
