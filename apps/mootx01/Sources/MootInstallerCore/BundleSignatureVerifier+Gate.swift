// BundleSignatureVerifier+Gate.swift
// MootInstallerCore: the single census verification authority.
// Trust-boundary overview: ProviderOwnershipProbe.swift.

import Foundation

extension BundleSignatureVerifier {

    /// Evaluate whether the daemon bundle executable is present and has a valid
    /// static code signature.
    ///
    /// This is the single verification authority for census exec sites and the
    /// disabled-plist staging operation in both `InstallCommand` and `UpgradeCommand`
    /// (three exec sites, one gate).  Call this BEFORE writing any
    /// LaunchAgent plist or running `DaemonBundle.runReadOnlyMode("census", ...)`.
    ///
    /// - Parameter homeDirectory: The user's home directory, used to locate the
    ///   bundle executable via `DaemonBundle.bundleExecutableURL(homeDirectory:)`.
    /// - Returns: `.absent` when no executable file is found, `.verified` when the
    ///   signature satisfies the requirement, `.unverified(userMessage:)` when the
    ///   binary is present but fails signature verification.  Never throws.
    public func gate(homeDirectory: URL) -> BundleCensusGate {
        let executable = DaemonBundle.bundleExecutableURL(homeDirectory: homeDirectory)
        guard FileManager.default.isExecutableFile(atPath: executable.path) else {
            return .absent
        }
        guard verify(executable) else {
            // A binary is present but cannot be verified: refuse both the census
            // exec and the plist staging.  Surface an actionable message to the user
            // so the situation is not silently swallowed.
            return .unverified(
                userMessage: "\u{26A0} Provider bundle present but its signature could " +
                    "not be verified; skipping provider census. No provider process was started."
            )
        }
        return .verified
    }
}
