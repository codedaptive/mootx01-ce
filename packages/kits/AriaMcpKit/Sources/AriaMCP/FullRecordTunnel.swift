import AriaMCPWire
import Foundation

// MARK: - S3 Full Record Data

/// One tunnel edge for the S3 full-record tunnels block.
public struct FullRecordTunnel: Sendable {
    /// True = outgoing (→); false = incoming (←).
    public let isOutgoing: Bool
    /// Target / source drawer UUID.
    public let otherID: String
    /// Edge label (e.g. "relates", "precedes").
    public let label: String

    public init(isOutgoing: Bool, otherID: String, label: String) {
        self.isOutgoing = isOutgoing
        self.otherID = otherID
        self.label = label
    }
}
