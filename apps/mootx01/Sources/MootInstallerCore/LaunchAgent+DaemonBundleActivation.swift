// LaunchAgent+DaemonBundleActivation.swift
//
// Installs the daemon bundle disabled, or writes and activates it enabled.
// macOS-only: launchd is the platform's service manager.

import Foundation

#if os(macOS)
extension LaunchAgent {
    /// Write the DISABLED bundle-form daemon plist and verify it by readback
    /// (post-install plist readback against the generator's source
    /// of truth). NEVER bootstraps: the daemon bundle registers disabled and
    /// activation is a separate step (`activateDaemonBundleEnabled`). No launchctl call happens here at all.
    public static func installDaemonBundleDisabled(homeDirectory: URL) -> Status {
        let fm = FileManager.default
        let plistURL = DaemonBundle.launchAgentPlistURL(homeDirectory: homeDirectory)
        let expected = makeDaemonBundlePlist(homeDirectory: homeDirectory)
        do {
            try fm.createDirectory(
                at: plistURL.deletingLastPathComponent(), withIntermediateDirectories: true
            )
            try expected.write(to: plistURL, atomically: true, encoding: .utf8)
        } catch {
            return .launchctlFailed("could not write daemon bundle plist: \(error)")
        }
        // Readback validation: the on-disk bytes must BE the generator's.
        // A mismatch (partial write, interference, wrong file) is reported,
        // never ignored — a plist that says something else is a different
        // registration than the one we claim to have made.
        guard let onDisk = try? String(contentsOf: plistURL, encoding: .utf8),
              onDisk == expected else {
            return .launchctlFailed("daemon bundle plist readback mismatch at \(plistURL.path)")
        }
        return .installedDisabled(plistPath: plistURL.path)
    }

    /// Write, read back, bootstrap, and start the production daemon-provider
    /// bundle. The write-only helper remains separately testable; this method
    /// is the physical installation boundary used by the shipping CLI.
    public static func activateDaemonBundleEnabled(homeDirectory: URL) -> Status {
        activateDaemonBundleEnabled(
            homeDirectory: homeDirectory,
            bootstrap: { plistURL, label in
                bootstrapJob(plistURL: plistURL, label: label, homeDirectory: homeDirectory)
            }
        )
    }

    /// Injectable form used to prove the shipping activation path without
    /// mutating the caller's live launchd domain in unit tests.
    static func activateDaemonBundleEnabled(
        homeDirectory: URL,
        bootstrap: (URL, String) -> (ok: Bool, detail: String)
    ) -> Status {
        let executableURL = DaemonBundle.bundleExecutableURL(homeDirectory: homeDirectory)
        guard FileManager.default.isExecutableFile(atPath: executableURL.path) else {
            return .binaryNotFound
        }
        switch installDaemonBundleEnabled(homeDirectory: homeDirectory) {
        case let .installed(plistPath, dashboardURL):
            let plistURL = URL(fileURLWithPath: plistPath)
            let result = bootstrap(plistURL, DaemonBundle.launchAgentLabel)
            guard result.ok else { return .launchctlFailed(result.detail) }
            return .installed(plistPath: plistPath, dashboardURL: dashboardURL)
        case let .launchctlFailed(message):
            return .launchctlFailed(message)
        case .binaryNotFound:
            return .binaryNotFound
        case .installedDisabled:
            return .launchctlFailed("enabled daemon bundle installation returned disabled status")
        }
    }
}
#endif
