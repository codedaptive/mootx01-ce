/// The canonical identity a lease binds a provider shell to: enough to name
/// WHICH signed artifact held a role, never enough to impersonate it.
public struct SigningIdentityDescriptor: Sendable, Equatable {
    /// The signing team.
    public let teamIdentifier: String
    /// The bundle identifier (empty string for a bare executable).
    public let bundleIdentifier: String
    /// The channel classification.
    public let signingClass: SignedProcessIdentity.SigningClass

    public init(
        teamIdentifier: String,
        bundleIdentifier: String,
        signingClass: SignedProcessIdentity.SigningClass
    ) {
        self.teamIdentifier = teamIdentifier
        self.bundleIdentifier = bundleIdentifier
        self.signingClass = signingClass
    }
}
