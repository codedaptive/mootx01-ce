/// A POSITIVE eligibility judgment: the only value that unlocks the rest of
/// the provider pipeline. Constructible solely by `ProviderEligibilityJudge`,
/// so holding one IS the proof that judgment ran.
public struct ProviderEligibility: Sendable, Equatable {
    /// The judged identity.
    public let identity: SignedProcessIdentity
    /// The matched, fully expanded team Keychain group
    /// (`<TEAMID>.com.codedaptive.mootx01.shared`).
    public let expandedKeychainGroup: String
    /// The matched App Group identifier.
    public let appGroupIdentifier: String
    /// The lease-binding identity of this shell.
    public let signingIdentity: SigningIdentityDescriptor

    // Internal on purpose: only the judge constructs eligibility.
    internal init(
        identity: SignedProcessIdentity,
        expandedKeychainGroup: String,
        appGroupIdentifier: String,
        signingIdentity: SigningIdentityDescriptor
    ) {
        self.identity = identity
        self.expandedKeychainGroup = expandedKeychainGroup
        self.appGroupIdentifier = appGroupIdentifier
        self.signingIdentity = signingIdentity
    }
}
