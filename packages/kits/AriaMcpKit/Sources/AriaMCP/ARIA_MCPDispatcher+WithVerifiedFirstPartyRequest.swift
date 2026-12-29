// ARIA_MCPDispatcher+WithVerifiedFirstPartyRequest.swift

extension ARIA_MCPDispatcher {
    /// Attach facts that were verified by the first-party HTTP router. This is
    /// internal so product composition cannot manufacture a trusted caller;
    /// the other minters of a call context are `FirstPartyInProcessProvider`,
    /// for the owner's own process, and `managerLane(_:)`, which needs the
    /// capability an authenticator issues and holds the no-grant
    /// policy.
    func withVerifiedFirstPartyRequest(
        _ authenticated: FirstPartyAuthenticatedRequest,
        identity: FirstPartyServerIdentity
    ) -> ARIA_MCPDispatcher {
        var copy = self
        copy.firstPartyIdentity = identity
        copy.firstPartyProviderCallContext = FirstPartyProviderCallContext(
            authenticated: authenticated,
            identity: identity
        )
        return copy
    }
}
