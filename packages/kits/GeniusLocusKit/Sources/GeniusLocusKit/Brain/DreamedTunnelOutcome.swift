// The dream sink's result for one candidate (R-284).

/// What the dream sink did with one candidate.
public enum DreamedTunnelOutcome: Sendable, Equatable {
    /// A dreamed tunnel was written under the candidate's id with its capture
    /// audit in one LocusKit transaction.
    case created(tunnelID: String)
    /// The pair's retired dreamed tunnel had its retired bit cleared with its
    /// mutate audit in one LocusKit transaction; no new row.
    case revived(tunnelID: String)
    /// The pair has a dreamed tunnel that is not retired; nothing written.
    case dreamedTunnelPresent(tunnelID: String)
    /// The pair has a declared tunnel; it is left as it is and nothing is written.
    case declaredTunnelPresent(tunnelID: String)
    /// The candidate did not pass the § 12.5 gate; nothing written for it.
    case gateNotPassed
    /// An endpoint names no live drawer (absent, tombstoned, or with no
    /// resolvable wing and room); nothing written.
    case endpointMissing(drawerID: String)
    /// The call's bound of creates plus revivals was already spent; nothing written.
    case boundReached
}
