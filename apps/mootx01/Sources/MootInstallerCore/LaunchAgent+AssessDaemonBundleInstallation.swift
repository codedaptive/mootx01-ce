// LaunchAgent+AssessDaemonBundleInstallation.swift
//
// Assesses the daemon-bundle installation by filesystem inspection alone.

import Foundation

extension LaunchAgent {
    /// Assess the daemon-bundle installation — pure filesystem inspection,
    /// no launchctl, no process interaction.
    ///
    /// Readiness (descriptor published + identity endpoint answering) is NOT
    /// assessed here. This function answers ONLY whether the installation
    /// artifacts are present and self-consistent: a healthy installation may
    /// still be starting, and a blocked one needs operator attention.
    ///
    /// - Parameter homeDirectory: the user's home directory.
    /// - Returns: `.ok` when plist and executable are present and consistent;
    ///   `.blocked` with a typed reason when any check fails.
    public static func assessDaemonBundleInstallation(homeDirectory: URL) -> InstallationAssessment {
        let plistURL = DaemonBundle.launchAgentPlistURL(homeDirectory: homeDirectory)
        let executableURL = DaemonBundle.bundleExecutableURL(homeDirectory: homeDirectory)

        // 1. Plist must exist at the expected location.
        guard FileManager.default.fileExists(atPath: plistURL.path) else {
            return .blocked(reason: .missingPlist)
        }
        // 2. Plist content must match the ENABLED generator's canonical bytes.
        //    Only the enabled plist is accepted; a disabled plist is a mismatch.
        guard let onDisk = try? String(contentsOf: plistURL, encoding: .utf8),
              onDisk == makeDaemonBundlePlistEnabled(homeDirectory: homeDirectory) else {
            return .blocked(reason: .plistContentMismatch)
        }
        // 3. Executable path named in the plist must exist.
        guard FileManager.default.fileExists(atPath: executableURL.path) else {
            return .blocked(reason: .missingExecutable)
        }
        // 4. The file at that path must be executable — a non-executable file
        //    would make launchd fail on every launch attempt, thrashing.
        guard FileManager.default.isExecutableFile(atPath: executableURL.path) else {
            return .blocked(reason: .executableNotExecutable)
        }
        return .ok(plistPath: plistURL.path, executablePath: executableURL.path)
    }
}
