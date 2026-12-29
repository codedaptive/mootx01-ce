import AriaMCP

public extension FirstPartyProviderClientContract {
    /// The provider tuple this native client was built to call. Keeping the
    /// construction here makes Community and Pro perform the same exact
    /// discovery negotiation before either caller escapes readiness.
    static let current = FirstPartyProviderClientContract(
        providerName: FirstPartyProviderCatalog.providerName,
        contractVersion: FirstPartyProviderCatalog.contractVersion,
        ariaSupportedVersion: FirstPartyProviderCatalog.supportedARIAVersion,
        capabilities: FirstPartyProviderCatalog.capabilities,
        capabilityDigest: FirstPartyProviderCatalog.capabilityDigest
    )
}
