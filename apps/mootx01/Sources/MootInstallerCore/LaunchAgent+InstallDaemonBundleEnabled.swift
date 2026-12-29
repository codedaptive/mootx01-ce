// LaunchAgent+InstallDaemonBundleEnabled.swift
//
// Writes the enabled daemon-bundle plist and verifies it by readback.

import Foundation

extension LaunchAgent {
    /// Write the ENABLED bundle-form daemon plist, verify it by readback, and
    /// confirm the service identity (label) and executable path are present.
    ///
    /// The installer activates the service with RunAtLoad=true/KeepAlive=true.
    /// The launchctl bootstrap side effect is
    /// physical evidence — it stays behind the existing physical boundary and
    /// is NOT performed here.  This function's contract is:
    ///   1. Write the enabled plist (deterministic bytes from the generator).
    ///   2. Read it back: the on-disk bytes must equal the generator's output.
    ///   3. Parse the readback to confirm the service identity (label) matches
    ///      `DaemonBundle.launchAgentLabel` and the executable path is the one
    ///      the generator produced.
    ///
    /// "Installation reports success only when the expected service identity
    /// and executable are registered".
    ///
    /// Returns `.installed(plistPath:dashboardURL:)` on success or
    /// `.launchctlFailed` when any step refuses.
    public static func installDaemonBundleEnabled(homeDirectory: URL) -> Status {
        let fm = FileManager.default
        let plistURL = DaemonBundle.launchAgentPlistURL(homeDirectory: homeDirectory)
        let expected = makeDaemonBundlePlistEnabled(homeDirectory: homeDirectory)

        // Write the enabled plist, creating parent directories as needed.
        do {
            try fm.createDirectory(
                at: plistURL.deletingLastPathComponent(), withIntermediateDirectories: true
            )
            try expected.write(to: plistURL, atomically: true, encoding: .utf8)
        } catch {
            return .launchctlFailed("could not write daemon bundle enabled plist: \(error)")
        }

        // Readback: the on-disk bytes must BE the generator's — a partial
        // write or interference is reported, never silently accepted.
        guard let onDisk = try? String(contentsOf: plistURL, encoding: .utf8),
              onDisk == expected else {
            return .launchctlFailed(
                "daemon bundle enabled plist readback mismatch at \(plistURL.path)"
            )
        }

        // Service-identity readback: parse the plist and confirm the label
        // and executable path are what the generator prescribed (
        // "installation reports success only when service identity and
        // executable are registered").
        guard let plistData = onDisk.data(using: .utf8),
              let obj = try? PropertyListSerialization.propertyList(from: plistData, format: nil),
              let dict = obj as? [String: Any],
              let label = dict["Label"] as? String,
              label == DaemonBundle.launchAgentLabel,
              let args = dict["ProgramArguments"] as? [String],
              let executablePath = args.first,
              executablePath == DaemonBundle.bundleExecutableURL(homeDirectory: homeDirectory).path
        else {
            return .launchctlFailed(
                "daemon bundle plist identity or executable path did not verify at \(plistURL.path)"
            )
        }

        // The dashboard URL for the provider is the resident daemon's
        // loopback endpoint (not the moot-mgr dashboard port).
        return .installed(
            plistPath: plistURL.path,
            dashboardURL: MootPaths.residentEndpointURL
        )
    }
}
