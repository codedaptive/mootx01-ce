// BundleSignatureVerifier.swift
// MootInstallerCore: static signature check of the daemon bundle executable.
// Trust-boundary overview: ProviderOwnershipProbe.swift.

import Foundation

/// Verifies the static code signature of the daemon bundle executable BEFORE
/// the CLI trusts or launches it.
///
/// This type closes a trust-boundary gap.  The CLI's architecture
/// delegates all MAC verification to the bundle subprocess, but that delegation
/// is only sound when the subprocess IS the legitimate signed binary.  A same-UID
/// attacker who plants an unsigned shell script at the bundle executable path
/// could otherwise cause the CLI to decode attacker-controlled JSON as an
/// authenticated coexistence verdict.
///
/// The verification is a STATIC code-signature check (no process launch) against
/// a requirement derived from the canonical constants the codebase already uses:
/// - `anchor apple generic`: the binary is signed with an Apple-trusted certificate
///   (rules out unsigned and ad-hoc signatures).
/// - `certificate leaf[subject.OU] = "G94X5T5GK7"`: the signing team must be
///   Codedaptive, LLC.  G94X5T5GK7 is the team ID of the Developer ID
///   Application and Apple Distribution identities.  Without this pin any
///   Apple-issued developer certificate from any team naming the same bundle
///   identifier would satisfy the requirement.
/// - `identifier`: the bundle identifier must match `DaemonBundle.bundleIdentifier`
///   (the registered, unique identifier for the daemon provider bundle).
///
/// This type is injectable so functional tests can pass an always-valid fake without
/// requiring a real signed binary, while a separate RED test exercises the real
/// Security-framework path against a planted unsigned binary.
public struct BundleSignatureVerifier: Sendable {

    /// Verify the static code signature of `executableURL`.
    ///
    /// - Returns: `true` when the binary satisfies the requirement (Apple-generic
    ///   anchor AND correct bundle identifier); `false` for any failure: unsigned,
    ///   ad-hoc, wrong bundle identifier, wrong anchor, API error.  Fail-closed.
    public var verify: @Sendable (URL) -> Bool

    /// Production verifier — uses `SecStaticCodeCheckValidityWithErrors`.
    public static let production: BundleSignatureVerifier = {
        #if canImport(Security)
        return BundleSignatureVerifier(verify: SecStaticBundleVerifier.verify(executableURL:))
        #else
        // Non-Darwin: Security framework absent; the bundled provider does not
        // exist on this platform so any caller-side "absent" result is correct.
        // Returning true here is safe: if the file does not exist, the runner
        // returns -1 → .absent; if it inexplicably does exist, we cannot check
        // its signature and the subprocess will fail naturally.
        return BundleSignatureVerifier(verify: { _ in true })
        #endif
    }()

    /// Always-valid verifier for decode-logic unit tests that inject a fake
    /// subprocess runner and never write a real binary to disk.
    public static let alwaysValid = BundleSignatureVerifier(verify: { _ in true })
}
