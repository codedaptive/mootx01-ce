import Foundation
#if canImport(Security)
import Security
#endif

#if canImport(Security)
/// Reads the process's own signed identity via `SecCodeCopySelf`.
///
/// The entitlements come from the SIGNED code object — the values the kernel
/// and `securityd` will actually enforce — not from an Info.plist or an
/// environment claim.
public struct SecCodeEntitlementReadback: EntitlementReadback {

    public init() {}

    /// Read back this process's signing class, team, and entitlements.
    ///
    /// Classification is by the leaf certificate's subject summary — the
    /// same strings Apple's signing identities carry ("Developer ID
    /// Application", "Apple Development", "Apple Distribution" /
    /// "3rd Party Mac Developer Application"). Anything signed that matches
    /// none of them is classified AD-HOC: an unprovable channel earns no
    /// channel, which fails closed at the eligibility judge.
    public func processIdentity() throws -> SignedProcessIdentity {
        var codeRef: SecCode?
        guard SecCodeCopySelf([], &codeRef) == errSecSuccess, let code = codeRef else {
            return Self.unsignedIdentity
        }
        var staticRef: SecStaticCode?
        guard SecCodeCopyStaticCode(code, [], &staticRef) == errSecSuccess, let staticCode = staticRef else {
            return Self.unsignedIdentity
        }
        var infoRef: CFDictionary?
        let flags = SecCSFlags(rawValue: kSecCSSigningInformation)
        guard SecCodeCopySigningInformation(staticCode, flags, &infoRef) == errSecSuccess,
              let info = infoRef as? [String: Any] else {
            return Self.unsignedIdentity
        }
        // An unsigned binary yields signing information with no identifier.
        guard info[kSecCodeInfoIdentifier as String] is String else {
            return Self.unsignedIdentity
        }

        let team = info[kSecCodeInfoTeamIdentifier as String] as? String
        let entitlements = info[kSecCodeInfoEntitlementsDict as String] as? [String: Any] ?? [:]
        let appGroups = entitlements["com.apple.security.application-groups"] as? [String] ?? []
        let keychainGroups = entitlements["keychain-access-groups"] as? [String] ?? []
        let bundle = Bundle.main.bundleIdentifier

        // kSecCodeSignatureAdhoc (0x2) in the signature flags marks an
        // ad-hoc signature regardless of what else the dictionary carries.
        let signatureFlags = (info[kSecCodeInfoFlags as String] as? UInt32) ?? 0
        if signatureFlags & 0x2 != 0 {
            return SignedProcessIdentity(
                signingClass: .adHoc, teamIdentifier: nil,
                applicationGroups: appGroups, keychainAccessGroups: keychainGroups,
                bundleIdentifier: bundle
            )
        }

        var signingClass = SignedProcessIdentity.SigningClass.adHoc
        if let certificates = info[kSecCodeInfoCertificates as String] as? [SecCertificate],
           let leaf = certificates.first,
           let summary = SecCertificateCopySubjectSummary(leaf) as String? {
            if summary.contains("Developer ID Application") {
                signingClass = .developerID
            } else if summary.contains("Apple Development") || summary.contains("Mac Developer") {
                signingClass = .appleDevelopment
            } else if summary.contains("Apple Distribution")
                        || summary.contains("3rd Party Mac Developer Application") {
                signingClass = .appleDistribution
            }
        }

        return SignedProcessIdentity(
            signingClass: signingClass,
            teamIdentifier: team,
            applicationGroups: appGroups,
            keychainAccessGroups: keychainGroups,
            bundleIdentifier: bundle
        )
    }

    /// The classification of a process with no usable signature.
    private static var unsignedIdentity: SignedProcessIdentity {
        SignedProcessIdentity(
            signingClass: .unsigned, teamIdentifier: nil,
            applicationGroups: [], keychainAccessGroups: [],
            bundleIdentifier: Bundle.main.bundleIdentifier
        )
    }
}
#endif
