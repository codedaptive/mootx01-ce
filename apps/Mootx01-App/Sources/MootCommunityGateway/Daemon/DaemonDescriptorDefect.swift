// macOS-only, as the rest of the daemon contract: iOS is embedded-only
// (EstatePlatformCapability.embeddedOnly) and has no resident provider.
#if os(macOS)

// MARK: - Compatibility

/// The single structural reason a descriptor was refused.
///
/// One named case per check so a refusal is diagnosable without re-running the
/// policy: "which gate closed" is the first question every daemon-connection
/// bug asks.
public enum DaemonDescriptorDefect: String, Sendable, Equatable, CaseIterable {

    /// The record uses a descriptor schema this client cannot parse.
    case unsupportedSchemaVersion

    /// The descriptor was published by a provider this client does not contract with.
    case unknownProvider

    /// The descriptor names a service other than the resident daemon.
    case unknownService

    /// The endpoint is not a literal loopback address, or not the loopback
    /// scheme, or carries no port. Any of the three means the client would be
    /// dialing something other than a daemon on this machine.
    case nonLoopbackEndpoint

    /// The daemon implements a different client/daemon contract revision.
    case unsupportedContractRevision

    /// The daemon expects an MCP protocol version this client does not speak.
    case unsupportedProtocolVersion

    /// The descriptor carries no binary version, so the handshake would have
    /// nothing to compare `serverInfo.version` against.
    case emptyBinaryVersion

    /// The daemon implements a different authentication scheme. Refused rather
    /// than negotiated: there is no weaker scheme this client will accept.
    case unsupportedAuthProtocol

    /// The descriptor names a root credential this client does not contract
    /// with.
    case unknownAuthKeyIdentifier

    /// The endpoint is not the exact contracted first-party endpoint.
    case wrongEndpoint

    /// `binaryVersion` is not a parseable `MAJOR.MINOR.PATCH`, so the
    /// compatibility range cannot be evaluated against it.
    case unparseableBinaryVersion

    /// The descriptor carries no MAC, or one of the wrong length. Structural:
    /// whether it VERIFIES is a separate question answered after this gate.
    case malformedDescriptorMAC

    /// A generation is older than one this client has already seen, so the
    /// descriptor is a stale record being presented as current.
    case staleGeneration

    /// A schema-3 descriptor arrived without a companion `ProviderVersionVector`.
    /// Schema-3 compatibility evaluation requires the vector; its absence means
    /// the descriptor is incomplete and cannot be acted on.
    case missingVersionVector
}

#endif // os(macOS)
