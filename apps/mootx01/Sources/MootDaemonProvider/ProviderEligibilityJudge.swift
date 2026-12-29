import MootProductIdentity

// MARK: - Signed-eligibility judgment
//
// Eligibility is judged from the shell's OWN signed entitlements, read back
// through the Security framework, before ANY side effect: before the lock,
// before the Keychain, before the estate, before the bind, before the
// descriptor. An unsigned, ad-hoc, wrong-team, or wrong-group shell exits
// here. This is the rule that a raw or self-built executable
// can never claim the team Keychain group or become an eligible first-party
// provider.

/// Judges a `SignedProcessIdentity` against the provider contract.
public enum ProviderEligibilityJudge {

    /// The canonical App Group PORTAL record. Not an AriaMCP constant because
    /// the App Group is a provider/packaging concern, not a wire concern —
    /// the wire contract deliberately carries no container identity.
    ///
    /// On macOS the SIGNED and
    /// RUNTIME identifier may be the team-prefixed form
    /// `<TEAMID>.group.com.codedaptive.mootx01` (Apple's emitted profile
    /// wildcard covers only that form), while entitlements files authored
    /// against the portal record carry this bare spelling. The judge accepts
    /// both and propagates WHICHEVER the shell's own signature declares,
    /// because `containerURL(forSecurityApplicationGroupIdentifier:)` must be
    /// handed the signed spelling.
    public static let requiredAppGroup = MootProductIdentity.Apple.appGroup

    /// The team Keychain group SUFFIX. The full group is always the runtime-
    /// expanded `<TEAMID>.` + this suffix read from the shell's own signed
    /// entitlements — never a compiled-in literal with a team prefix
    public static let requiredKeychainGroupSuffix = MootProductIdentity.Keychain.sharedAccessGroup

    /// Judge eligibility. Refuses the four ineligible classes:
    /// unsigned, ad-hoc, wrong-team, wrong-group.
    ///
    /// Order of judgment: signature class first (an unsigned or ad-hoc claim
    /// is worthless regardless of what it claims), then the App Group and the
    /// Keychain-group suffix (wrong-group), then the team prefix of the
    /// matched group (wrong-team). Every branch fails closed.
    ///
    /// - Returns: The positive judgment.
    /// - Throws: `DaemonProviderError.ineligible` naming the refused class.
    public static func judge(_ identity: SignedProcessIdentity) throws -> ProviderEligibility {
        switch identity.signingClass {
        case .unsigned:
            throw DaemonProviderError.ineligible(.unsigned)
        case .adHoc:
            // Ad-hoc entitlement CLAIMS are unenforced by any authority, so
            // the claims are not even examined.
            throw DaemonProviderError.ineligible(.adHocSigned)
        case .developerID, .appleDevelopment, .appleDistribution:
            break
        }
        // A signed process without a team cannot own a team Keychain group;
        // whatever group it claims, no team backs the claim.
        guard let team = identity.teamIdentifier, !team.isEmpty else {
            throw DaemonProviderError.ineligible(.wrongTeam)
        }
        // Accept the portal record or the team-prefixed runtime spelling
        // and remember which one the SIGNATURE says —
        // that exact string is what the container resolver must be handed.
        let runtimeAppGroup = team + "." + Self.requiredAppGroup
        guard let matchedAppGroup = identity.applicationGroups.first(where: {
            $0 == Self.requiredAppGroup || $0 == runtimeAppGroup
        }) else {
            throw DaemonProviderError.ineligible(.wrongGroup)
        }
        let suffix = "." + Self.requiredKeychainGroupSuffix
        let candidates = identity.keychainAccessGroups.filter { $0.hasSuffix(suffix) }
        guard !candidates.isEmpty else {
            throw DaemonProviderError.ineligible(.wrongGroup)
        }
        // The matched group's prefix must be the SIGNING team — a group
        // expanded under someone else's prefix is someone else's group.
        guard let matched = candidates.first(where: { String($0.dropLast(suffix.count)) == team }) else {
            throw DaemonProviderError.ineligible(.wrongTeam)
        }
        return ProviderEligibility(
            identity: identity,
            expandedKeychainGroup: matched,
            appGroupIdentifier: matchedAppGroup,
            signingIdentity: SigningIdentityDescriptor(
                teamIdentifier: team,
                bundleIdentifier: identity.bundleIdentifier ?? "",
                signingClass: identity.signingClass
            )
        )
    }
}
