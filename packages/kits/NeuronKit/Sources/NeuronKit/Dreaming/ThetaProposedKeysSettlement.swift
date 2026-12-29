/// Settles THETA's proposed-key memory against the tunnels that exist now.
///
/// A proposed key whose pair has an active tunnel is settled: it leaves the
/// memory, and the tunnel itself keeps the pair suppressed. A key with no
/// active tunnel (its proposal rejected or still pending) stays, so the pair
/// is not proposed again; once its tunnel is gone the pair may be proposed
/// again.
enum ThetaProposedKeysSettlement {
    /// The proposed keys that have no active tunnel.
    static func remainingKeys(proposed: Set<String>, activeTunnelKeys: Set<String>) -> Set<String> {
        proposed.subtracting(activeTunnelKeys)
    }
}
