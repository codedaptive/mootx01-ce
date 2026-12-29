import Foundation
import LocusKit
/// Outcome of one `endorseTunnel` call.
public struct TunnelEndorsementOutcome: Sendable, Equatable {
    public let tunnelID: String
    /// True when this call added a NEW distinct endorser; false when it
    /// was an idempotent re-endorsement (timestamp refresh only).
    public let newEndorser: Bool
    /// Distinct endorser count after this call.
    public let distinctEndorsers: Int
    /// True when the tunnel is now contested (bit 15).
    public let contested: Bool
}
