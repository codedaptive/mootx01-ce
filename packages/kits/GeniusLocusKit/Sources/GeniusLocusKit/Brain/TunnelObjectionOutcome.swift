import Foundation
import LocusKit
/// Outcome of one `objectToTunnel` call.
public struct TunnelObjectionOutcome: Sendable, Equatable {
    public let tunnelID: String
    /// True when the objection withdrew the proposal (no model
    /// endorsement existed — the AI-rejected path, recorded in the
    /// ledger so a surface can reopen it).
    public let withdrawn: Bool
    /// True when the tunnel is now contested (bit 15) — it had a model
    /// endorsement, so it STAYS `.proposed` and floats to the top of
    /// its tier band for user attention.
    public let contested: Bool
}
