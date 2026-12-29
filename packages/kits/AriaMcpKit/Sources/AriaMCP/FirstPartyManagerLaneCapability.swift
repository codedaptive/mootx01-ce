/// The right to open manager lanes for one estate (R-363, S-515).
///
/// `ARIA_MCPDispatcher.managerLane(_:)` takes this, not a bare
/// `FirstPartyServerIdentity`, so no public call mints a trusted-review
/// manager session from the public identity alone. The initializer is
/// `internal`: outside the module's own tests, the one issuer is
/// `FirstPartyAuthServer.managerLaneCapability()`,
/// which issues it once per authenticator and only when the installation root
/// reads, the same bar the authenticated first-party lane sets.
public struct FirstPartyManagerLaneCapability: Sendable {
    /// The estate identity a manager lane built from this capability carries.
    let identity: FirstPartyServerIdentity

    init(identity: FirstPartyServerIdentity) {
        self.identity = identity
    }
}
