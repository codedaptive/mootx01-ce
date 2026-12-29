// macOS-only, as FirstPartyDaemonAuthenticator is: iOS is embedded-only
// (EstatePlatformCapability.embeddedOnly) and has no resident provider.
#if os(macOS)

/// Why a first-party authentication attempt failed.
///
/// Deliberately coarse at the boundary: the cases name which STAGE failed, never
/// which byte differed. A finer-grained error is an oracle.
public enum FirstPartyAuthenticationError: Error, Equatable, Sendable {

    /// The descriptor's MAC did not verify under the installation root.
    case descriptorNotAuthentic

    /// The descriptor was authentic but this client does not contract with it.
    case incompatibleDescriptor(DaemonCompatibility)

    /// The installation root could not be obtained. Fail-closed: never treated
    /// as "no authentication required".
    case rootUnavailable

    /// The challenge step failed, or the server's proof did not verify.
    case challengeFailed

    /// The establish step failed, or the establishment proof did not verify.
    case establishmentFailed

    /// The daemon's authenticated `serverInfo` disagreed with the descriptor.
    case identityMismatch
}

#endif // os(macOS)
