import AriaMCPWire
import Foundation

// MARK: - S5 Edge Row Data

/// One edge row for the S5 graph-edge surface (§11.8).
/// The far endpoint renders the S2 pick fields (UUID, subject, bestSpan,
/// sscFacts, event time) without a score column.
public struct EdgeRow: Sendable {
    public let tunnelID: String
    /// The edge kind/label. Lifecycle suffix "(lifecycle)" appended when not active.
    public let kindLabel: String
    /// Lifecycle; nil or "active" = no suffix appended to kindLabel.
    public let lifecycle: String?
    /// Far endpoint rendered as S2 pick fields.
    public let farEndpoint: CandidateRowData

    public init(tunnelID: String, kindLabel: String, lifecycle: String? = nil,
                farEndpoint: CandidateRowData) {
        self.tunnelID = tunnelID; self.kindLabel = kindLabel
        self.lifecycle = lifecycle; self.farEndpoint = farEndpoint
    }
}
