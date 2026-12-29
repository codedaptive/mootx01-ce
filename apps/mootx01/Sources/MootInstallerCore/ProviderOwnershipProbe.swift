// ProviderOwnershipProbe.swift
// MootInstallerCore — authenticated live-owner detection seam.
//
// Architecture: subprocess-delegated authentication.
//
// The CLI process (`mootx01`) has no `com.apple.security.application-groups`
// or `keychain-access-groups` entitlements.  FileManager.containerURL(for:)
// returns nil; SecItemCopyMatching returns errSecMissingEntitlement.  All
// MAC verification of the descriptor and preference therefore MUST happen
// inside the signed bundle subprocess, which DOES carry these entitlements.
//
// This probe calls `DaemonBundle.runReadOnlyMode("owner-status", homeDirectory:)`
// and decodes the single-line JSON result.  It never performs MAC operations
// itself.  All ProviderDaemonProvider types used here are for the RETURN TYPE
// vocabulary only (ProviderKind, VersionCompatibilityVerdict) — the values
// themselves come from the subprocess output.
//
// TRUST BOUNDARY: delegating all MAC verification to the
// subprocess is only sound when the subprocess IS the legitimate signed binary.
// ProviderOwnershipProbe verifies the bundle executable's static code signature
// (via `BundleSignatureVerifier`) BEFORE running it.  A planted unsigned or
// wrong-identity binary is refused with .unauthenticated; it is never executed
// and its JSON output is never decoded.
//
// A source-text test (RequirementOUPinTests) reads SecStaticBundleVerifier's
// requirement string in this file, so that block stays here beside the probe.

import Foundation
#if canImport(Security)
import Security
#endif
import MootDaemonProvider

#if canImport(Security)
/// Real Security-framework implementation of the static bundle signature check.
///
/// Called by `BundleSignatureVerifier.production`.  Public so the RED exploit
/// test in `ProviderOwnershipProbeTests` can inject it directly against a
/// planted unsigned binary.
public enum SecStaticBundleVerifier {

    /// Verify the static code signature of the bundle executable at `executableURL`.
    ///
    /// Requirement string source:
    /// - `anchor apple generic`: cited from the Apple Developer documentation for
    ///   Developer-ID / App Store distribution; rules out unsigned and ad-hoc.
    /// - `certificate leaf[subject.OU] = "G94X5T5GK7"`: pins the signing team to
    ///   Codedaptive, LLC.  G94X5T5GK7 is the team ID of the Developer ID Application
    ///   and Apple Distribution identities.  Closes the gap where any Apple-issued
    ///   cert naming the same bundle identifier would satisfy the requirement without the OU pin.
    /// - `identifier "..."`: pinned to `DaemonBundle.bundleIdentifier`, the
    ///   registered, unique identifier defined in `DaemonBundle.swift`.
    ///
    /// - Returns: `true` when the binary satisfies the requirement; `false` for any
    ///   failure.  Never throws — all errors map to `false` (fail-closed).
    public static func verify(executableURL: URL) -> Bool {
        var staticCodeRef: SecStaticCode?
        guard SecStaticCodeCreateWithPath(executableURL as CFURL, [], &staticCodeRef) == errSecSuccess,
              let staticCode = staticCodeRef else {
            // Cannot create a static code object: path may be unreadable, the bundle
            // structure may be malformed, or an unexpected Security error occurred.
            return false
        }
        // Requirement: Apple-generic anchor (not unsigned, not ad-hoc) AND the signing
        // team is G94X5T5GK7 (Codedaptive, LLC) AND the binary's bundle identifier
        // matches the canonical DaemonBundle.bundleIdentifier.  The OU pin is the
        // critical addition: without it any Apple-issued developer certificate naming
        // the same bundle identifier from any team would satisfy the anchor+identifier
        // requirement.
        let requirement = "anchor apple generic and certificate leaf[subject.OU] = \"G94X5T5GK7\" and identifier \"\(DaemonBundle.bundleIdentifier)\""
        var reqRef: SecRequirement?
        guard SecRequirementCreateWithString(requirement as CFString, [], &reqRef) == errSecSuccess,
              let req = reqRef else {
            // Requirement string parse failure: unexpected — the string is a
            // compile-time constant derived from DaemonBundle.bundleIdentifier and
            // the literal team-ID G94X5T5GK7; a parse failure is unexpected.
            return false
        }
        return SecStaticCodeCheckValidityWithErrors(staticCode, [], req, nil) == errSecSuccess
    }
}
#endif

/// The single authenticated live-owner detection seam.
///
/// Shared by `InstallCommand`, `UpgradeCommand`, and `StatusCommand` so the
/// three commands cannot independently drift in their coexistence logic
/// ("parallel copies fail").
///
/// Calls `DaemonBundle.runReadOnlyMode("owner-status", homeDirectory:)` and
/// decodes its JSON result into an `OwnershipProbeOutcome`.  Never elects a
/// winner, never kills a process, never starts a second provider.
///
/// **Trust boundary:** The subprocess-delegation model is only
/// sound when the subprocess IS the legitimate signed binary.  Before invoking
/// the runner, `detect()` verifies the bundle executable's static code signature
/// via the injected `BundleSignatureVerifier`.  A planted unsigned or wrong-
/// identity binary is refused with `.unauthenticated` — never `.absent` (which
/// would permit a normal install over an unknown tampered state) — before it is
/// ever executed or its JSON decoded.
public struct ProviderOwnershipProbe: Sendable {

    /// The bundle signature verifier seam.
    ///
    /// Called with the bundle executable URL when the file exists on disk, BEFORE
    /// the subprocess is launched.  Failure maps to `.unauthenticated` (not
    /// `.absent`): returning `.absent` for a failed verification would permit a
    /// normal install over an unknown tampered state — an attacker could plant an
    /// unsigned binary that reports absence, triggering install that overwrites a
    /// legitimate owner.
    ///
    /// Production: `BundleSignatureVerifier.production` (SecStaticCode check).
    /// Test injection: `BundleSignatureVerifier.alwaysValid` for decode-logic tests
    /// that never write a real binary to disk; the real verifier for RED exploit tests.
    let signatureVerifier: BundleSignatureVerifier

    /// The subprocess runner seam.
    ///
    /// Production: `DaemonBundle.runReadOnlyMode(_:homeDirectory:)`.
    /// Test injection: deterministic fake that returns crafted JSON, so the
    /// probe's decode logic is verified without requiring a real bundle binary.
    let runner: @Sendable (String, URL) -> (code: Int32, output: String?)

    /// Production initialiser — delegates to the real daemon bundle subprocess
    /// with the real Security-framework signature verifier.
    public init() {
        self.signatureVerifier = .production
        self.runner = { mode, home in
            DaemonBundle.runReadOnlyMode(mode, homeDirectory: home)
        }
    }

    /// Testable initialiser.
    ///
    /// - Parameters:
    ///   - runner: A subprocess runner fake so the probe's JSON decoding logic is
    ///     verified without requiring a real signed bundle binary or Keychain.
    ///   - verifier: A signature verifier.  Defaults to `BundleSignatureVerifier.alwaysValid`
    ///     so decode-logic tests that inject a fake runner need no additional seam.
    ///     Pass `BundleSignatureVerifier(verify: SecStaticBundleVerifier.verify(executableURL:))`
    ///     for RED exploit tests that exercise the real Security-framework path.
    internal init(
        runner: @Sendable @escaping (String, URL) -> (code: Int32, output: String?),
        verifier: BundleSignatureVerifier = .alwaysValid
    ) {
        self.runner = runner
        self.signatureVerifier = verifier
    }
}
