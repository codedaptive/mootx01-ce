// macOS-only, as the rest of the daemon contract: iOS is embedded-only
// (EstatePlatformCapability.embeddedOnly) and has no resident provider.
#if os(macOS)
import AriaMCPWire
import Foundation

extension DaemonCompatibilityPolicy {

    /// Judge one descriptor.
    ///
    /// Gate order is deliberate: the schema is checked first because every
    /// later field's meaning depends on it, identity next because a descriptor
    /// from the wrong publisher should be refused before its contents are given
    /// any weight, the endpoint next because it is the field that decides
    /// whether traffic leaves this machine, and capabilities last because they
    /// are the only check whose answer is a list rather than a single defect.
    ///
    /// - Parameter descriptor: The published record to judge.
    /// - Returns: `.compatible`, or the first gate that closed.
    public func evaluate(_ descriptor: DaemonDescriptor) -> DaemonCompatibility {
        guard descriptor.schemaVersion == schemaVersion else {
            return .invalidDescriptor(.unsupportedSchemaVersion)
        }
        guard descriptor.providerIdentifier == providerIdentifier else {
            return .invalidDescriptor(.unknownProvider)
        }
        guard descriptor.serviceIdentifier == serviceIdentifier else {
            return .invalidDescriptor(.unknownService)
        }
        guard Self.isLoopbackEndpoint(descriptor.endpoint) else {
            return .invalidDescriptor(.nonLoopbackEndpoint)
        }
        // Loopback is necessary but not sufficient. The first-party lane has
        // exactly one endpoint, compared whole — a loopback URL carrying a
        // query, a fragment, userinfo, or a different path is still not it.
        guard descriptor.endpoint.absoluteString == DaemonContract.firstPartyEndpoint else {
            return .invalidDescriptor(.wrongEndpoint)
        }
        guard descriptor.authProtocol == DaemonContract.authProtocol else {
            return .invalidDescriptor(.unsupportedAuthProtocol)
        }
        guard descriptor.authKeyIdentifier == DaemonContract.authKeyIdentifier else {
            return .invalidDescriptor(.unknownAuthKeyIdentifier)
        }
        guard descriptor.contractRevision == contractRevision else {
            return .invalidDescriptor(.unsupportedContractRevision)
        }
        guard descriptor.mcpProtocolVersion == mcpProtocolVersion else {
            return .invalidDescriptor(.unsupportedProtocolVersion)
        }
        guard !descriptor.binaryVersion.isEmpty else {
            return .invalidDescriptor(.emptyBinaryVersion)
        }
        // Structural MAC check only. Whether it VERIFIES needs the installation
        // root and happens in the authenticator; a descriptor whose MAC is the
        // wrong shape is refused here so the authenticator never sees one.
        guard descriptor.descriptorMAC.count == 32 else {
            return .invalidDescriptor(.malformedDescriptorMAC)
        }
        let missing = requiredCapabilities.subtracting(descriptor.capabilities)
        guard missing.isEmpty else {
            return .missingCapabilities(missing.sorted())
        }
        // Version range last, because it is the only gate whose answer is an
        // ACTION for the user rather than a refusal. A descriptor that fails any
        // gate above is malformed or hostile; one that reaches here is
        // well-formed and merely on the wrong side of a supported range.
        guard let found = SemanticVersion(descriptor.binaryVersion) else {
            return .invalidDescriptor(.unparseableBinaryVersion)
        }
        if found < DaemonContract.minimumDaemonVersion {
            return .updateDaemonRequired(found: found, minimum: DaemonContract.minimumDaemonVersion)
        }
        if found >= DaemonContract.maximumDaemonVersionExclusive {
            return .updateAppRequired(
                found: found, maximumExclusive: DaemonContract.maximumDaemonVersionExclusive
            )
        }
        return .compatible
    }

    /// Judge a descriptor against a generation pair this client has already
    /// seen, refusing a record that moves either generation backwards.
    ///
    /// Separate from `evaluate` because it needs history: monotonicity is a
    /// property of a SEQUENCE of descriptors, not of any one of them. A daemon
    /// that republishes with a lower generation is either stale or replayed, and
    /// neither is a record to act on.
    ///
    /// - Parameters:
    ///   - descriptor: The record to judge.
    ///   - lastCredentialGeneration: Highest credential generation seen, if any.
    ///   - lastDescriptorGeneration: Highest descriptor generation seen, if any.
    public func evaluate(
        _ descriptor: DaemonDescriptor,
        lastCredentialGeneration: UInt64?,
        lastDescriptorGeneration: UInt64?
    ) -> DaemonCompatibility {
        if let last = lastCredentialGeneration, descriptor.credentialGeneration < last {
            return .invalidDescriptor(.staleGeneration)
        }
        if let last = lastDescriptorGeneration, descriptor.descriptorGeneration < last {
            return .invalidDescriptor(.staleGeneration)
        }
        return evaluate(descriptor)
    }
}

#endif // os(macOS)
