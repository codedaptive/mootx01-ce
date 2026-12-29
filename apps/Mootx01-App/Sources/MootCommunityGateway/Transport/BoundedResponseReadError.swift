// macOS-only, with HTTPTransport, its one user: iOS is embedded-only
// (EstatePlatformCapability.embeddedOnly) and has no daemon to reach.
#if os(macOS)

/// These read failures are translated into the transport's public, redacted
/// error surface at the call site.
enum BoundedResponseReadError: Error, Sendable {
    case redirect(Int)
    case unexpectedStatus(Int)
    case malformed
    case wrongMediaType
    case tooLarge
    case timeout
    case connection
}

#endif // os(macOS)
