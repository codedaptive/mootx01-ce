/// Revokes every live first-party session. The production conformer is
/// AriaMCP's `FirstPartyAuthServer` (`revokeAllSessions`), consumed through
/// its existing public API; tests inject counting fakes.
public protocol SessionRevocationAuthority: Sendable {
    /// Drop every session and outstanding challenge.
    func revokeAllSessions() async
}
