// MARK: - Manager lane

extension FirstPartyAuthServer {
    /// Issue this authenticator's one manager-lane capability (R-363, S-515).
    ///
    /// No public call mints trusted review from the public identity alone:
    /// `ARIA_MCPDispatcher.managerLane(_:)` needs this capability, and an
    /// authenticator issues it once, and only when its installation root
    /// reads. Outside AriaMCP a server is built only through the Keychain
    /// entry (or, in a DEBUG build, the SPI test entry), so issuing the
    /// capability takes a server whose root reads. In release builds the bar
    /// is the Keychain entitlement: a caller without it cannot mint a manager
    /// session or lane. The `@_spi(FirstPartyTestRoot)` test entry supplies its
    /// own root and is build-gated, compiled out of release. What the bar does
    /// not stop is said in `FirstPartyAuthServer+Entries.swift`.
    ///
    /// The flag is set before the `await`, so of two concurrent calls only
    /// one reaches the root. A root fault rethrows the provider's
    /// `FirstPartyAuthError` and the shot stays spent: it fails closed.
    ///
    /// - Throws: `FirstPartyManagerLaneCapabilityError.alreadyIssued` on every
    ///   call after the first; the root provider's error on a root fault.
    public func managerLaneCapability() async throws -> FirstPartyManagerLaneCapability {
        guard !managerLaneCapabilityIssued else {
            throw FirstPartyManagerLaneCapabilityError.alreadyIssued
        }
        managerLaneCapabilityIssued = true
        _ = try await rootProvider.installationRoot()
        // Read after the suspension: `republish(descriptor:)` may have landed.
        return FirstPartyManagerLaneCapability(identity: identity)
    }
}
