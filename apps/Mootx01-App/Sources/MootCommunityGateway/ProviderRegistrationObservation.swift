// macOS-only, with MootClientState: the registration observation is an input of
// MootClientStateProjection, which projects macOS-only DaemonReadinessState. iOS is
// embedded-only (EstatePlatformCapability.embeddedOnly) and has no daemon connection.
#if os(macOS)

/// What the resident provider's registration looks like.
///
/// Mirrors the cases of `SMAppService.Status` as a platform-independent value
/// so `MootClientStateProjection` can be exercised on any platform.
public enum ProviderRegistrationObservation: String, Sendable, Equatable, CaseIterable {

    /// The provider has never been registered.
    case notRegistered

    /// Registered, and waiting on the user to approve it in System Settings.
    case requiresApproval

    /// Registered and approved.
    case enabled

    /// launchd cannot resolve the provider bundle — a broken installation.
    case notFound
}

#endif // os(macOS)
