// One REM-ALPHA co-recall pair handed to the dream sink (R-284).

import Foundation

/// One REM-ALPHA co-recall pair handed to the dream sink.
public struct DreamedTunnelCandidate: Sendable, Equatable {
    /// One endpoint drawer; it becomes the source of a created tunnel. The
    /// pair is unordered: a tunnel in either direction is the pair's tunnel.
    public let sourceDrawerID: String
    /// The other endpoint drawer; the target of a created tunnel.
    public let targetDrawerID: String
    /// The daemon's § 12.5 decision for this pair.
    public let gate: DreamGateVerdict
    /// Id of the tunnel row a create writes; unused by every other outcome.
    /// The caller supplies it so the sink stays deterministic.
    public let newTunnelID: UUID

    /// Creates a candidate from the daemon's pair, gate decision and new-row id.
    public init(sourceDrawerID: String, targetDrawerID: String, gate: DreamGateVerdict, newTunnelID: UUID) {
        self.sourceDrawerID = sourceDrawerID
        self.targetDrawerID = targetDrawerID
        self.gate = gate
        self.newTunnelID = newTunnelID
    }
}
