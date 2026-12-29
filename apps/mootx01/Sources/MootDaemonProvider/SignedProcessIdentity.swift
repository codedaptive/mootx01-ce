/// The signing facts of the running process, as read back from its own code
/// signature. This is an OBSERVATION record; judgment happens in
/// `ProviderEligibilityJudge`.
public struct SignedProcessIdentity: Sendable, Equatable {

    /// The distribution channel of the process's signature.
    public enum SigningClass: String, Sendable, Equatable, CaseIterable {
        /// Developer ID Application — direct distribution.
        case developerID = "developer-id"
        /// Apple Development — local development signing.
        case appleDevelopment = "apple-development"
        /// Apple Distribution — App Store channel.
        case appleDistribution = "apple-distribution"
        /// A signature with no team behind it.
        case adHoc = "ad-hoc"
        /// No signature at all.
        case unsigned
    }

    /// The signature's channel classification.
    public let signingClass: SigningClass
    /// The signing team, `nil` for ad-hoc and unsigned processes.
    public let teamIdentifier: String?
    /// `com.apple.security.application-groups` from the SIGNED entitlements.
    public let applicationGroups: [String]
    /// `keychain-access-groups` from the SIGNED entitlements — the runtime-
    /// EXPANDED values (team prefix already substituted), never literals.
    public let keychainAccessGroups: [String]
    /// The bundle identifier, when one is present.
    public let bundleIdentifier: String?

    public init(
        signingClass: SigningClass,
        teamIdentifier: String?,
        applicationGroups: [String],
        keychainAccessGroups: [String],
        bundleIdentifier: String?
    ) {
        self.signingClass = signingClass
        self.teamIdentifier = teamIdentifier
        self.applicationGroups = applicationGroups
        self.keychainAccessGroups = keychainAccessGroups
        self.bundleIdentifier = bundleIdentifier
    }
}
