// macOS-only, as FirstPartyDaemonAuthenticator is: iOS is embedded-only
// (EstatePlatformCapability.embeddedOnly) and has no resident provider.
#if os(macOS)

/// Supplies the installation root to the client half.
///
/// The app reads the same data-protection Keychain item the daemon does, in the
/// same fully expanded access group. Injected so tests can drive the handshake
/// without entitlements.
public protocol FirstPartyInstallationRootProviding: Sendable {
    func installationRoot() async throws -> [UInt8]
}

#endif // os(macOS)
