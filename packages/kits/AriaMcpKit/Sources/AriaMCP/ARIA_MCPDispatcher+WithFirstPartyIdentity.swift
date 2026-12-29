// ARIA_MCPDispatcher+WithFirstPartyIdentity.swift

extension ARIA_MCPDispatcher {
    /// This dispatcher, carrying a first-party identity, for one authenticated
    /// dispatch.
    ///
    /// `internal`, so code outside the module cannot attach an identity. Its
    /// callers are the module's tests; the first-party router uses
    /// `withVerifiedFirstPartyRequest(_:identity:)`. Value copy preserves
    /// `communityHandler`.
    func withFirstPartyIdentity(_ identity: FirstPartyServerIdentity) -> ARIA_MCPDispatcher {
        var copy = self
        copy.firstPartyIdentity = identity
        copy.firstPartyProviderCallContext = nil
        return copy
    }
}
